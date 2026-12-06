#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$DeploymentDirectory,
    [string]$DataDirectory,
    [string]$RuntimeManifestPath,
    [string]$PiRuntimePath,
    [string]$OllamaDirectory,
    [switch]$ProvisionPi,
    [ValidateRange(1,65535)][int]$Port = 31579,
    [string[]]$IgnoredWindow = @('firefox::', 'excel::'),
    [ValidateSet('release-local', 'release')][string]$BuildProfile = 'release-local',
    [switch]$Build,
    [ValidateSet('Desktop', 'DesktopAndCli')][string]$BuildScope = 'Desktop',
    [switch]$AllowColdCache, # Permit the launcher's first build after manifest/toolchain changes.
    [switch]$RegisterStartup,
    [switch]$Launch, # Compatibility: startup is now the default.
    [switch]$PrepareOnly,
    [ValidateRange(1,300)][int]$ShutdownTimeoutSeconds = 60,
    [bool]$SensitiveDebugLogging = $true,
    # Owner-authorised keyboard privacy relaxations (default none): `none`,
    # `all`, or a comma-separated list of executables. Not carried over from
    # an earlier deployment: each deployment states them explicitly.
    [string]$UiaPasswordStateUnsupportedProcesses = 'none',
    [string]$UiaFocusWithoutKeyboardFocusProcesses = 'none',
    # Relaxed processes whose decisions may also authorise entered-text reads
    # (default none; same list format and rules as the relaxations above).
    [string]$EnteredTextRelaxedProcesses = 'none',
    # Entered-text capture (default off): recorded in the manifest and passed to
    # the GUI at each start. Not carried over from an earlier deployment.
    [switch]$EnteredTextCapture,
    # Keystroke drop alerts (temporary diagnostic): passed to this start only,
    # never recorded in the manifest or the login-startup entry.
    [switch]$DropAlerts,
    [ValidateRange(1, 1000)][int]$DropAlertThreshold = 3,
    [ValidateRange(0, 32)][int]$DropAlertKeys = 0,
    [switch]$PlanOnly
)
$ErrorActionPreference = 'Stop'
if ($Launch -and $PrepareOnly) { throw 'Choose automatic startup or -PrepareOnly, not both.' }
if ($PSBoundParameters.ContainsKey('BuildScope') -and !$Build) { throw '-BuildScope requires -Build.' }
if ($AllowColdCache -and !$Build) { throw '-AllowColdCache requires -Build.' }
Import-Module (Join-Path $PSScriptRoot 'Deployment.psm1') -Force
$UiaPasswordStateUnsupportedProcesses = ConvertTo-DeploymentProcessList $UiaPasswordStateUnsupportedProcesses
$UiaFocusWithoutKeyboardFocusProcesses = ConvertTo-DeploymentProcessList $UiaFocusWithoutKeyboardFocusProcesses
$EnteredTextRelaxedProcesses = ConvertTo-DeploymentProcessList $EnteredTextRelaxedProcesses
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..')).Path
$private = Join-Path $repo '.local'
if (!$DeploymentDirectory) { $DeploymentDirectory = Join-Path $private 'deployment' }
if (!$DataDirectory) { $DataDirectory = Join-Path $private 'production-data' }
if (!$RuntimeManifestPath) { $RuntimeManifestPath = Join-Path $private 'gui-trial-runtime\runtime.json' }
if (!$OllamaDirectory) { $OllamaDirectory = Join-Path $env:LOCALAPPDATA 'Programs\Ollama' }
$OllamaDirectory = [IO.Path]::GetFullPath($OllamaDirectory)
$DeploymentDirectory = Assert-DeploymentPath $DeploymentDirectory $private
$DataDirectory = Assert-DeploymentPath $DataDirectory $private
if ($DataDirectory -ieq $DeploymentDirectory -or
    $DataDirectory.StartsWith($DeploymentDirectory + '\', [StringComparison]::OrdinalIgnoreCase) -or
    $DeploymentDirectory.StartsWith($DataDirectory + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Use separate deployment and data directories.'
}
$binary = Join-Path $DeploymentDirectory 'release'
$manifestPath = Join-Path $DeploymentDirectory 'deployment.json'
$guiBuild = Join-Path $repo "apps\screenpipe-app-tauri\src-tauri\target\$BuildProfile"
$cliBuild = Join-Path $repo "target\$BuildProfile"
$launchScript = Join-Path $PSScriptRoot 'Start-ScreenWise.ps1'
$buildTasks = if (!$Build) { @() } elseif ($BuildScope -eq 'DesktopAndCli') {
    @('DesktopBuild', 'RootBuild')
} else { @('DesktopBuild') }
if ($PlanOnly) {
    [pscustomobject]@{ build_requested = [bool]$Build; build_scope = $BuildScope; build_tasks = @($buildTasks); allow_cold_cache = [bool]$AllowColdCache;
        profile = $BuildProfile; deployment = $binary;
        gui_source = $guiBuild; recorder_source = $cliBuild;
        data = $DataDirectory; port = $Port; register_startup = [bool]$RegisterStartup;
        launch = !$PrepareOnly; prepare_only = [bool]$PrepareOnly; graceful_shutdown = !$PrepareOnly; shutdown_timeout_seconds = $ShutdownTimeoutSeconds;
        sensitive_debug_logging = $SensitiveDebugLogging; webview_manifest = $RuntimeManifestPath; pi_included = $true;
        uia_password_state_unsupported_processes = $UiaPasswordStateUnsupportedProcesses;
        uia_focus_without_keyboard_focus_processes = $UiaFocusWithoutKeyboardFocusProcesses;
        entered_text_relaxed_processes = $EnteredTextRelaxedProcesses;
        entered_text_capture = [bool]$EnteredTextCapture;
        pi_runtime = $PiRuntimePath; pi_tool_mode = 'recording-api-only'; provision_pi = [bool]$ProvisionPi } | ConvertTo-Json
    return
}
Write-Host "Starting ScreenWise $BuildProfile deployment."
$old = $null
if (Test-Path -LiteralPath $manifestPath) {
    $old = Read-DeploymentManifest $manifestPath $private
    if ($old.binary_directory -ine $binary -or $old.data_directory -ine $DataDirectory -or [int]$old.port -ne $Port) {
        throw 'Existing deployment data/port differs. Supply the original values; no migration is automatic.'
    }
} elseif (Test-Path -LiteralPath $binary) {
    throw 'Existing binary directory has no deployment manifest; refusing to replace unowned files.'
}
Assert-DeploymentDataConfiguration $DataDirectory $Port $private
if ($PrepareOnly -and @(Get-DeploymentProcesses $binary).Count) {
    throw '-PrepareOnly never stops a running app. Quit the deployed instance from its tray before preparing files.'
}
# Validate registration errors before spending on a candidate or stopping capture.
$startupValue = $null
if ($RegisterStartup) {
    $powershell = (Get-Process -Id $PID).Path
    if ((Split-Path -Leaf $powershell) -notin @('pwsh.exe', 'powershell.exe')) {
        throw 'Register login startup from a normal PowerShell console, not an embedded host.'
    }
    if ((Get-ExecutionPolicy) -in @('Restricted', 'AllSigned')) {
        throw 'The current script execution policy does not allow this unsigned startup launcher. No policy was changed.'
    }
    $startupValue = '"{0}" -NoProfile -WindowStyle Hidden -File "{1}" -ManifestPath "{2}"' -f $powershell, $launchScript, $manifestPath
    $startupKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    $startupName = 'ScreenWiseLocalDeployment'
    # Get-ItemPropertyValue throws for a missing value even when told to continue.
    $existing = (Get-ItemProperty -LiteralPath $startupKey -ErrorAction SilentlyContinue).$startupName
    if ($existing -and $existing -cne $startupValue) { throw 'Conflicting login-startup entry; it was not overwritten.' }
}
if (!$PiRuntimePath -and $old -and $old.PSObject.Properties['pi_runtime_directory']) {
    $PiRuntimePath = $old.pi_runtime_directory
}
if (!$PiRuntimePath) {
    $PiRuntimePath = Join-Path $private 'pi-runtimes\0.75.4\pi-agent'
    if (!(Test-Path -LiteralPath $PiRuntimePath)) {
        # Adopt the one remaining explicitly provisioned package in place. Inspect
        # package paths only; never open chats, capture stores or trial evidence.
        $parents = Join-Path $private 'pi-execution-validation'
        $candidates = @()
        if (Test-Path -LiteralPath $parents) {
            foreach ($parent in @(Get-ChildItem -LiteralPath $parents -Directory)) {
                $candidate = Join-Path $parent.FullName 'data\pi-agent'
                if (Test-Path -LiteralPath $candidate -PathType Container) { $candidates += $candidate }
            }
        }
        if ($candidates.Count -eq 1) { $PiRuntimePath = $candidates[0] }
        elseif ($candidates.Count -gt 1) { throw 'Multiple Pi runtime candidates. Select one explicitly with -PiRuntimePath.' }
    }
}
$PiRuntimePath = Assert-DeploymentPath $PiRuntimePath $private
if (!(Test-Path -LiteralPath $PiRuntimePath)) {
    if (!$ProvisionPi) { throw 'Pinned Pi is missing. Supply -PiRuntimePath for an existing package, or explicitly use -ProvisionPi to download it once.' }
    & (Join-Path $repo 'scripts\windows\Provision-ScreenWisePi.ps1') -DataDir (Split-Path -Parent $PiRuntimePath)
}
$PiRuntimePath = Assert-DeploymentPiRuntime $PiRuntimePath $private $DataDirectory $DeploymentDirectory
$piItems = @(Get-ChildItem -LiteralPath $PiRuntimePath -Recurse -Force)
if (@($piItems | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }).Count) {
    throw 'Shared Pi package contains a filesystem link; it was not adopted.'
}
$ollamaPaths = @((Join-Path $OllamaDirectory 'ollama.exe'), (Join-Path $OllamaDirectory 'ollama app.exe'),
    (Join-Path $OllamaDirectory 'lib\ollama\llama-server.exe'))
foreach ($path in $ollamaPaths) { $null = Get-Item -LiteralPath $path -ErrorAction Stop }
if ($Build) {
    $builder = Join-Path $repo 'scripts\windows\build\Invoke-ScreenWiseBuild.ps1'
    $frontend = Join-Path $repo 'apps\screenpipe-app-tauri'
    $buildLog = Join-Path $DeploymentDirectory ('build-' + [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ') + '.log')
    $null = New-Item -ItemType Directory -Path $DeploymentDirectory -Force
    try {
        Write-Host 'Building frontend assets...'
        Push-Location $frontend
        try {
            # Export with provisioned packages; skip acquisition-capable prebuild hooks.
            # Windows PowerShell turns redirected native stderr (e.g. Next.js
            # "Compiled with warnings") into terminating errors under 'Stop';
            # the exit code decides success instead.
            $previousPreference = $ErrorActionPreference
            try {
                $ErrorActionPreference = 'Continue'
                if ($VerbosePreference -eq 'Continue') {
                    & node node_modules/next/dist/bin/next build
                } else {
                    & node node_modules/next/dist/bin/next build 2>&1 | ForEach-Object {
                        if ($_ -is [Management.Automation.ErrorRecord]) { $_.Exception.Message } else { [string]$_ }
                    } | Set-Content -LiteralPath $buildLog -Encoding UTF8
                }
                $frontendExit = $LASTEXITCODE
            } finally { $ErrorActionPreference = $previousPreference }
            if ($frontendExit -ne 0) { throw "Frontend export failed (exit $frontendExit)." }
        } finally { Pop-Location }
        foreach ($task in $buildTasks) {
            Write-Host "Building $task ($BuildProfile)..."
            $buildArgs = @{ Task = $task; BuildProfile = $BuildProfile }
            if ($AllowColdCache) { $buildArgs.AllowColdCache = $true }
            $null = & $builder @buildArgs -PlanOnly
            if ($VerbosePreference -eq 'Continue') {
                & $builder @buildArgs
            } else {
                # The launcher converts Cargo stderr itself and throws on failure.
                & $builder @buildArgs *>&1 | ForEach-Object { [string]$_ } |
                    Add-Content -LiteralPath $buildLog -Encoding UTF8
            }
        }
    } catch {
        if (Test-Path -LiteralPath $buildLog) {
            Write-Host 'Build output (last 80 lines):'
            Get-Content -LiteralPath $buildLog -Tail 80 | ForEach-Object { Write-Host $_ }
            Write-Host "Full build output: $buildLog"
        }
        throw
    }
}
$guiFile = Get-Item -LiteralPath (Join-Path $guiBuild 'screenpipe-app.exe')
if (!(Test-DeploymentQuitCapability $guiFile.FullName)) {
    throw 'The selected GUI does not advertise graceful-quit support. Build the settled candidate before deploying (-Build).'
}
# Warn, without refusing, when source feeding the GUI changed after it was built.
$sourceState = Get-DeploymentSourceState -Repository $repo -BuiltUtc $guiFile.LastWriteTimeUtc
$guiBuilt = $guiFile.LastWriteTime.ToString('yyyy-MM-dd HH:mm')
if ($null -eq $sourceState.stale) {
    Write-Warning "Could not compare the GUI (built $guiBuilt) with its source: git is unavailable."
} elseif ($sourceState.stale) {
    Write-Warning ("The GUI was built $guiBuilt, but $($sourceState.changed_since_build) source file(s) " +
        "feeding it changed afterwards, e.g. $($sourceState.examples -join ', '). The deployed app may not " +
        'match the current source; rerun with -Build to rebuild the frontend and GUI first.')
}
$runtime = Get-Content -Raw -LiteralPath $RuntimeManifestPath | ConvertFrom-Json
if ($runtime.schema -cne 'screenwise.gui-trial-runtime.v1') { throw 'Unsupported prepared WebView2 manifest.' }
# Reuse the existing private WebView2 installation; no new runtime/model/package copy.
$webview = Assert-DeploymentPath $runtime.webview2_executable $private
$null = Get-Item -LiteralPath $webview -ErrorAction Stop
$copies = @(
    [pscustomobject]@{Name='screenpipe-app.exe'; Source=(Join-Path $guiBuild 'screenpipe-app.exe')},
    [pscustomobject]@{Name='screenpipe.exe'; Source=(Join-Path $cliBuild 'screenpipe.exe')},
    [pscustomobject]@{Name='bun.exe'; Source=(Join-Path $guiBuild 'bun.exe')},
    [pscustomobject]@{Name='ffmpeg.exe'; Source=(Join-Path $cliBuild 'ffmpeg.exe')},
    [pscustomobject]@{Name='ffprobe.exe'; Source=(Join-Path $cliBuild 'ffprobe.exe')},
    [pscustomobject]@{Name='libopenblas.dll'; Source=(Join-Path $cliBuild 'libopenblas.dll')},
    [pscustomobject]@{Name='onnxruntime.dll'; Source=(Join-Path $cliBuild 'onnxruntime.dll')},
    [pscustomobject]@{Name='assets'; Source=(Join-Path $guiBuild 'assets')}
)
foreach ($copy in $copies) { $null = Get-Item -LiteralPath $copy.Source -ErrorAction Stop }
# Do not follow links while staging native resources from a build directory.
foreach ($copy in $copies) {
    $items = @(Get-Item -LiteralPath $copy.Source -Force)
    if ($items[0].PSIsContainer) { $items += @(Get-ChildItem -LiteralPath $copy.Source -Recurse -Force) }
    if (@($items | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }).Count) {
        throw 'A build resource is a filesystem link; it was not copied.'
    }
}
$null = New-Item -ItemType Directory -Path $DeploymentDirectory -Force
# Complete all candidate copies before interrupting the installed app.
Write-Host 'Staging deployment files...'
$staging = New-DeploymentStaging $binary $copies
$extensionDirectory = Join-Path $staging 'assets\pi'
$null = New-Item -ItemType Directory -Path $extensionDirectory -Force
foreach ($name in @('recording-api.ts','recording-api-core.mjs')) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "pi\$name") -Destination (Join-Path $extensionDirectory $name) -ErrorAction Stop
}
$candidateFiles = @(Get-ChildItem -LiteralPath $staging -File -Recurse) +
    @(Get-Item -LiteralPath $webview) + @($piItems | Where-Object { !$_.PSIsContainer }) + @(Get-Item -LiteralPath $ollamaPaths)
$candidate = [pscustomobject]@{files=@($candidateFiles | ForEach-Object {
    [pscustomobject]@{path=$_.FullName; length=$_.Length; modified_utc=$_.LastWriteTimeUtc.ToString('o')}
})}
$guiHash = (Get-FileHash -LiteralPath (Join-Path $staging 'screenpipe-app.exe') -Algorithm SHA256).Hash
if (!(Test-DeploymentQuitCapability (Join-Path $staging 'screenpipe-app.exe'))) {
    throw 'The staged GUI does not advertise graceful-quit support; no shutdown was requested.'
}
Assert-DeploymentFiles $candidate
Assert-DeploymentDataConfiguration $DataDirectory $Port $private
Write-Host 'Checking the running ScreenWise instance...'
if ($old) { Stop-DeploymentInstance -Manifest $old -TimeoutSeconds $ShutdownTimeoutSeconds -PrepareOnly:$PrepareOnly }
elseif (@(Get-DeploymentProcesses $binary).Count) { throw 'Unowned deployed processes are running; no command was sent.' }
# Recheck prepared runtime and process quiescence immediately before replacement.
Assert-DeploymentFiles $candidate
$active = @(Get-DeploymentProcesses $binary | ForEach-Object { $_.ExecutablePath })
Write-Host 'Copying files into the deployment...'
Publish-DeploymentFiles -BinaryDirectory $binary -StagingDirectory $staging -ActiveExecutables $active
$null = New-Item -ItemType Directory -Path $DataDirectory -Force
$group = if ($old) { $old.firewall_group } else { 'ScreenWise-Deployment-' + [Guid]::NewGuid().ToString('N') }
$files = @(Get-ChildItem -LiteralPath $binary -File -Recurse | ForEach-Object {
    [ordered]@{ path=$_.FullName; length=$_.Length; modified_utc=$_.LastWriteTimeUtc.ToString('o') }
})
$wi = Get-Item -LiteralPath $webview
$files += [ordered]@{ path=$wi.FullName; length=$wi.Length; modified_utc=$wi.LastWriteTimeUtc.ToString('o') }
foreach ($file in @($piItems | Where-Object { !$_.PSIsContainer }) + @(Get-Item -LiteralPath $ollamaPaths)) {
    $files += [ordered]@{ path=$file.FullName; length=$file.Length; modified_utc=$file.LastWriteTimeUtc.ToString('o') }
}
$manifest = [ordered]@{
    schema='screenwise.local-deployment.v2'; profile=$BuildProfile; sensitive_debug_logging=$SensitiveDebugLogging; deployed_utc=[DateTime]::UtcNow.ToString('o');
    uia_password_state_unsupported_processes=$UiaPasswordStateUnsupportedProcesses;
    uia_focus_without_keyboard_focus_processes=$UiaFocusWithoutKeyboardFocusProcesses;
    entered_text_relaxed_processes=$EnteredTextRelaxedProcesses;
    entered_text_capture=[bool]$EnteredTextCapture;
    binary_directory=$binary; data_directory=$DataDirectory; port=$Port; firewall_group=$group;
    gui_executable=(Join-Path $binary 'screenpipe-app.exe'); cli_executable=(Join-Path $binary 'screenpipe.exe');
    graceful_quit_protocol='ScreenWise.GracefulQuit.v1'; gui_sha256=$guiHash;
    bun_executable=(Join-Path $binary 'bun.exe'); ffmpeg_executable=(Join-Path $binary 'ffmpeg.exe');
    ffprobe_executable=(Join-Path $binary 'ffprobe.exe'); webview2_executable=$webview;
    webview2_directory=(Split-Path -Parent $webview); initial_ignored_windows=@($IgnoredWindow); files=$files;
    pi_runtime_directory=$PiRuntimePath; pi_package_version='0.75.4'; pi_tool_mode='recording-api-only';
    ollama_executables=$ollamaPaths; ollama_directory=$OllamaDirectory; pi_model='ministral-3';
    # Source provenance at deployment time: HEAD, uncommitted build-input changes,
    # and build-input files changed after the GUI build (null when git is unavailable).
    source_commit=$sourceState.commit; source_uncommitted_inputs=$sourceState.uncommitted_inputs;
    source_changed_since_gui_build=$sourceState.changed_since_build
}
$manifest | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $manifestPath -Encoding utf8
# Per-user launcher record: a GUI started any other way (taskbar, Start menu,
# Explorer, a cold screenpipe:// link) then stays in its non-recording safe state
# and offers a relaunch through this launcher.
Write-DeploymentLaunchMarker -StartScript $launchScript -ManifestPath $manifestPath
if ($RegisterStartup) {
    # Startup uses the same fail-closed launcher, never a direct executable command.
    # Get-ItemPropertyValue throws for a missing value even when told to continue.
    $existing = (Get-ItemProperty -LiteralPath $startupKey -ErrorAction SilentlyContinue).$startupName
    if ($existing -and $existing -cne $startupValue) { throw 'Conflicting login-startup entry; it was not overwritten.' }
    # Never New-Item -Force an existing key: it recreates it, deleting every other value.
    if (!(Test-Path -LiteralPath $startupKey)) { $null = New-Item -Path $startupKey }
    Set-ItemProperty -LiteralPath $startupKey -Name $startupName -Value $startupValue
}
Write-Host "Deployed $BuildProfile binaries."
Write-Verbose "Deployment directory: $binary"
Write-Verbose "Persistent recording data: $DataDirectory"
Write-Verbose "Shared Pi runtime: $PiRuntimePath"
if ($PrepareOnly) {
    Write-Host 'Prepared only; ScreenWise was not started.'
} else {
    Write-Host 'Checking startup prerequisites and starting ScreenWise...'
    $startupArguments = @{}
    if ($DropAlerts) {
        $startupArguments = @{ DropAlerts = $true; DropAlertThreshold = $DropAlertThreshold; DropAlertKeys = $DropAlertKeys }
    }
    try { Invoke-DeploymentStartup -StartupScript $launchScript -ManifestPath $manifestPath -StartupArguments $startupArguments }
    catch {
        Write-Host ("To retry after fixing the error: & '{0}' -ManifestPath '{1}'" -f $launchScript.Replace("'", "''"), $manifestPath.Replace("'", "''"))
        throw
    }
}
