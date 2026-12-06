#Requires -Version 5.1
Set-StrictMode -Version Latest

function Convert-DeploymentNativePath {
    param([string]$Path)
    # Keep rule/manifest paths canonical; use extended spelling only for native
    # filesystem metadata. .NET Framework FileInfo can report long files absent.
    $full = [IO.Path]::GetFullPath($Path)
    if ($full.StartsWith('\\?\', [StringComparison]::Ordinal)) { return $full }
    if ($full.StartsWith('\\', [StringComparison]::Ordinal)) { return '\\?\UNC\' + $full.Substring(2) }
    return '\\?\' + $full
}

function Assert-DeploymentPath {
    param([string]$Path, [string]$PrivateRoot)
    $full = [IO.Path]::GetFullPath($Path)
    $root = [IO.Path]::GetFullPath($PrivateRoot).TrimEnd('\')
    if (!$full.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Deployment and recording paths must remain below the repository .local directory.'
    }
    $cursor = $full
    while ($cursor) {
        # Native metadata avoids repeated provider overhead across package files.
        # Missing future paths are allowed; permission/other inspection errors fail.
        try {
            if ([IO.File]::GetAttributes((Convert-DeploymentNativePath $cursor)) -band [IO.FileAttributes]::ReparsePoint) {
                throw 'Deployment refuses filesystem links and junctions.'
            }
        } catch [IO.FileNotFoundException] {} catch [IO.DirectoryNotFoundException] {}
        $cursor = [IO.Path]::GetDirectoryName($cursor)
    }
    return $full
}

function Assert-DeploymentBackupDirectory {
    param([string]$Path, [string]$BinaryDirectory)
    # Deliberately not Assert-DeploymentPath: the whole point of this setting is
    # that backups can live on a different disk from the repository .local root.
    # Still reject every channel that would route the bytes through an OS
    # component other than the recorder itself: the SMB redirector (UNC), the
    # WebClient service (WebDAV) and raw device namespaces.
    if ([string]::IsNullOrEmpty($Path)) { throw 'Backup directory cannot be empty.' }
    $components = $Path -split '[\\/]'
    if (@($components | Where-Object { $_ -ieq 'DavWWWRoot' -or $_ -match '@SSL$' }).Count) {
        throw 'Backup directory must not be a WebDAV path.'
    }
    if ($Path -match '^[\\/][\\/]\?[\\/]UNC[\\/]') {
        throw 'Backup directory must not be a network share (UNC) path.'
    }
    if ($Path -match '^[\\/][\\/]\.[\\/]') {
        throw 'Backup directory must not be a device-namespace path.'
    }
    if ($Path -match '^[\\/][\\/]\?[\\/]') {
        # Only a plain `\\?\<drive>:\` long-path spelling is a local path; any
        # other `\\?\` form (UNC was already caught above) is a raw device
        # namespace handle.
        if ($Path -notmatch '^[\\/][\\/]\?[\\/][A-Za-z]:[\\/]') {
            throw 'Backup directory must not be a device-namespace path.'
        }
        $Path = $Path.Substring(4)
    } elseif ($Path -match '^[\\/][\\/]') {
        throw 'Backup directory must not be a network share (UNC) path.'
    } elseif (![IO.Path]::IsPathRooted($Path)) {
        throw 'Backup directory must be an absolute local path.'
    }
    $full = [IO.Path]::GetFullPath($Path)
    $root = [IO.Path]::GetPathRoot($full)
    if (!$root -or !(Test-Path -LiteralPath $root)) {
        throw 'Backup directory drive does not exist.'
    }
    if ([IO.DriveInfo]::new($root).DriveType -eq 'Network') {
        # A lexical UNC/WebDAV/device check above does not catch a drive letter
        # mapped to a remote share (e.g. `net use Z: \\host\share`); the bytes
        # still leave over SMB even though the path form looks local.
        throw 'Backup directory must not be on a network-mapped drive.'
    }
    if ($full -ieq $BinaryDirectory -or
        $full.StartsWith($BinaryDirectory + '\', [StringComparison]::OrdinalIgnoreCase) -or
        $BinaryDirectory.StartsWith($full + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Backup directory must not be inside the deployed binary directory.'
    }
    return $full
}

function Get-DeploymentRemoteAddresses {
    return @('0.0.0.0-126.255.255.255', '128.0.0.0-255.255.255.255',
        '::', '::2-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff')
}

function Get-DeploymentRules {
    param($Manifest)
    $items = @(
        @('app', $Manifest.gui_executable), @('recorder', $Manifest.cli_executable),
        @('bun', $Manifest.bun_executable), @('ffmpeg', $Manifest.ffmpeg_executable),
        @('ffprobe', $Manifest.ffprobe_executable), @('webview2', $Manifest.webview2_executable)
    )
    foreach ($item in $items) {
        [pscustomobject]@{ Name = "$($Manifest.firewall_group)-$($item[0])"; Program = $item[1] }
    }
    if ($Manifest.PSObject.Properties['ollama_executables']) {
        $index = 0
        foreach ($program in $Manifest.ollama_executables) {
            [pscustomobject]@{ Name = "$($Manifest.firewall_group)-ollama-$index"; Program = $program }
            $index++
        }
    }
}

function Assert-DeploymentPiRuntime {
    param([string]$Path, [string]$PrivateRoot, [string]$DataDirectory, [string]$BinaryDirectory)
    $Path = Assert-DeploymentPath $Path $PrivateRoot
    if ((Split-Path -Leaf $Path) -ine 'pi-agent' -or $Path.StartsWith($DataDirectory + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Use a shared pi-agent runtime separate from production recording data.'
    }
    foreach ($protected in @($DataDirectory, $BinaryDirectory)) {
        if ($protected -and ($Path -ieq $protected -or
            $Path.StartsWith($protected + '\', [StringComparison]::OrdinalIgnoreCase) -or
            $protected.StartsWith($Path + '\', [StringComparison]::OrdinalIgnoreCase))) {
            throw 'Shared Pi runtime must be separate from recording data and replaceable deployment files.'
        }
    }
    $package = Join-Path $Path 'node_modules\@earendil-works\pi-coding-agent'
    $json = Join-Path $package 'package.json'
    $null = Assert-DeploymentPath $json $PrivateRoot
    $metadata = Get-Content -Raw -LiteralPath $json | ConvertFrom-Json
    if ($metadata.name -cne '@earendil-works/pi-coding-agent' -or $metadata.version -cne '0.75.4') {
        throw 'Shared Pi package must be @earendil-works/pi-coding-agent 0.75.4.'
    }
    $entry = Join-Path $package 'dist\cli.js'
    $null = Assert-DeploymentPath $entry $PrivateRoot
    $null = Get-Item -LiteralPath $entry -ErrorAction Stop
    foreach ($dependency in @('@earendil-works\pi-ai','cross-spawn')) {
        $locations = @(Join-Path (Join-Path $Path 'node_modules') "$dependency\package.json")
        $locations += Join-Path (Join-Path $package 'node_modules') "$dependency\package.json"
        $existing = @($locations | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
        if (!$existing.Count) { throw "Shared Pi dependency is missing: $dependency" }
        foreach ($file in $existing) { $null = Assert-DeploymentPath $file $PrivateRoot }
    }
    return $Path
}

function Get-DeploymentRuleIfPresent {
    param([string]$Name, [string]$Store)
    $lookupErrors = @()
    $result = @(Get-NetFirewallRule -PolicyStore $Store -Name $Name -ErrorAction SilentlyContinue -ErrorVariable lookupErrors)
    foreach ($errorRecord in $lookupErrors) {
        if ($errorRecord.CategoryInfo.Category -ne [Management.Automation.ErrorCategory]::ObjectNotFound) {
            throw $errorRecord
        }
    }
    return $result
}

function Assert-DeploymentRule {
    param($Rule, [string]$Program, [string]$Group)
    $app = @($Rule | Get-NetFirewallApplicationFilter)
    $address = @($Rule | Get-NetFirewallAddressFilter)
    $port = @($Rule | Get-NetFirewallPortFilter)
    $remote = @($address.RemoteAddress | Sort-Object -Unique)
    $wanted = @(Get-DeploymentRemoteAddresses | Sort-Object -Unique)
    if ($app.Count -ne 1 -or ![StringComparer]::OrdinalIgnoreCase.Equals($app[0].Program, $Program) -or
        "$($Rule.Group)" -cne $Group -or "$($Rule.Enabled)" -ne 'True' -or
        "$($Rule.Direction)" -ne 'Outbound' -or "$($Rule.Action)" -ne 'Block' -or
        "$($Rule.Profile)" -ne 'Any' -or "$($port.Protocol)" -ne 'Any' -or
        "$($address.LocalAddress)" -ne 'Any' -or "$($port.LocalPort)" -ne 'Any' -or
        "$($port.RemotePort)" -ne 'Any' -or (Compare-Object $wanted $remote)) {
        throw "Conflicting or incomplete firewall rule: $($Rule.Name)"
    }
}

function Assert-DeploymentFiles {
    param($Manifest)
    foreach ($file in $Manifest.files) {
        $actual = [IO.FileInfo]::new((Convert-DeploymentNativePath $file.path))
        $actual.Refresh()
        $expectedUtc = $file.modified_utc
        # Some PowerShell versions parse JSON UTC strings as DateTime objects.
        if ($expectedUtc -is [DateTime]) { $expectedUtc = $expectedUtc.ToUniversalTime().ToString('o') }
        elseif ($expectedUtc -is [DateTimeOffset]) { $expectedUtc = $expectedUtc.UtcDateTime.ToString('o') }
        if (!$actual.Exists -or ($actual.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
            $actual.Length -ne $file.length -or
            $actual.LastWriteTimeUtc.ToString('o') -cne $expectedUtc) {
            throw "Deployed runtime file changed; redeploy before starting: $($file.path)"
        }
    }
}

# `none`, `all`, or a comma-separated list of executable basenames.
function ConvertTo-DeploymentProcessList {
    param([string]$Value)
    $text = "$Value".Trim()
    if (!$text -or $text -ieq 'none') { return 'none' }
    if ($text -ieq 'all') { return 'all' }
    $names = @($text -split '[,;]' | ForEach-Object { $_.Trim().ToLowerInvariant() } | Where-Object { $_ })
    foreach ($name in $names) {
        if ($name -notmatch '^[a-z0-9][a-z0-9._-]{0,63}$') { throw "Invalid process name in list: $name" }
    }
    if (!$names) { return 'none' }
    return (($names | ForEach-Object { if ($_.EndsWith('.exe')) { $_ } else { "$_.exe" } }) -join ',')
}

# Owner-authorised process lists: the GUI child's environment variable and the
# manifest field that holds each. The two keyboard privacy relaxations, and the
# relaxed processes whose decisions may also authorise entered-text reads.
$script:DeploymentProcessListVariables = @(
    @('SCREENWISE_UIA_PASSWORD_STATE_UNSUPPORTED_PROCESSES', 'uia_password_state_unsupported_processes'),
    @('SCREENWISE_UIA_FOCUS_WITHOUT_KEYBOARD_FOCUS_PROCESSES', 'uia_focus_without_keyboard_focus_processes'),
    @('SCREENWISE_ENTERED_TEXT_RELAXED_PROCESSES', 'entered_text_relaxed_processes'))

# Only a manifest value reaches the GUI child; inherited values are always
# removed first.
function Set-DeploymentKeyboardRelaxations {
    param([Parameter(Mandatory)][Diagnostics.ProcessStartInfo]$StartInfo, [Parameter(Mandatory)]$Manifest)
    foreach ($pair in $script:DeploymentProcessListVariables) {
        $StartInfo.EnvironmentVariables.Remove($pair[0])
        if ($Manifest.PSObject.Properties[$pair[1]]) {
            $value = ConvertTo-DeploymentProcessList $Manifest.($pair[1])
            if ($value -ne 'none') { $StartInfo.EnvironmentVariables[$pair[0]] = $value }
        }
    }
}

# Entered-text capture reaches the GUI child only when the manifest turns it on
# (a JSON true); an inherited value is always removed first.
function Set-DeploymentEnteredTextCapture {
    param([Parameter(Mandatory)][Diagnostics.ProcessStartInfo]$StartInfo, [Parameter(Mandatory)]$Manifest)
    $StartInfo.EnvironmentVariables.Remove('SCREENWISE_ENTERED_TEXT_CAPTURE')
    if ($Manifest.PSObject.Properties['entered_text_capture'] -and $Manifest.entered_text_capture -is [bool] -and
        $Manifest.entered_text_capture) {
        $StartInfo.EnvironmentVariables['SCREENWISE_ENTERED_TEXT_CAPTURE'] = '1'
    }
}

function Read-DeploymentManifest {
    param([string]$Path, [string]$PrivateRoot, [switch]$SkipRuntimeValidation)
    $Path = Assert-DeploymentPath $Path $PrivateRoot
    $m = Get-Content -Raw -LiteralPath $Path | ConvertFrom-Json
    if ($m.schema -notin @('screenwise.local-deployment.v1','screenwise.local-deployment.v2') -or
        $m.profile -cnotin @('release-local','release')) { throw 'Unsupported deployment manifest.' }
    if ($m.PSObject.Properties['sensitive_debug_logging'] -and $m.sensitive_debug_logging -isnot [bool]) {
        throw 'Sensitive debug logging must be a boolean.'
    }
    if ($m.PSObject.Properties['entered_text_capture'] -and $m.entered_text_capture -isnot [bool]) {
        throw 'Entered-text capture must be a boolean.'
    }
    foreach ($name in @($script:DeploymentProcessListVariables | ForEach-Object { $_[1] })) {
        if ($m.PSObject.Properties[$name] -and (ConvertTo-DeploymentProcessList $m.$name) -cne $m.$name) {
            throw "Invalid keyboard privacy relaxation list: $name"
        }
    }
    $binaryRoot = Assert-DeploymentPath $m.binary_directory $PrivateRoot
    $dataRoot = Assert-DeploymentPath $m.data_directory $PrivateRoot
    if ($binaryRoot -ieq $dataRoot -or $dataRoot.StartsWith($binaryRoot + '\', [StringComparison]::OrdinalIgnoreCase) -or
        $binaryRoot.StartsWith($dataRoot + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Recording data and deployed binaries must be separate directories.'
    }
    if ($m.PSObject.Properties['backup_directory']) {
        $m.backup_directory = Assert-DeploymentBackupDirectory $m.backup_directory $binaryRoot
    }
    foreach ($name in @('gui_executable', 'cli_executable', 'bun_executable', 'ffmpeg_executable', 'ffprobe_executable')) {
        $p = Assert-DeploymentPath $m.$name $PrivateRoot
        if ((Split-Path -Parent $p) -ine $binaryRoot) { throw 'Executable outside the deployed binary directory.' }
    }
    $webview = Assert-DeploymentPath $m.webview2_executable $PrivateRoot
    if ((Split-Path -Parent $webview) -ine $m.webview2_directory) { throw 'WebView2 directory mismatch.' }
    foreach ($file in $m.files) {
        if ($m.PSObject.Properties['ollama_executables'] -and $m.ollama_executables -contains $file.path) {
            $null = Assert-DeploymentPath $file.path $m.ollama_directory
        } else {
            $null = Assert-DeploymentPath $file.path $PrivateRoot
        }
    }
    if ($m.schema -ceq 'screenwise.local-deployment.v2') {
        if (!$SkipRuntimeValidation) {
            $null = Assert-DeploymentPiRuntime $m.pi_runtime_directory $PrivateRoot $dataRoot (Split-Path -Parent $binaryRoot)
        }
        if ($m.pi_package_version -cne '0.75.4' -or $m.pi_tool_mode -cne 'recording-api-only' -or @($m.ollama_executables).Count -ne 3) {
            throw 'Incomplete Pi deployment configuration.'
        }
        $expectedOllama = @((Join-Path $m.ollama_directory 'ollama.exe'),
            (Join-Path $m.ollama_directory 'ollama app.exe'),
            (Join-Path $m.ollama_directory 'lib\ollama\llama-server.exe'))
        if (Compare-Object $expectedOllama @($m.ollama_executables)) { throw 'Ollama executable inventory differs.' }
    }
    if ($m.firewall_group -notmatch '^ScreenWise-Deployment-[0-9a-f]{32}$' -or
        [int]$m.port -lt 1 -or [int]$m.port -gt 65535) { throw 'Invalid deployment configuration.' }
    return $m
}

function Test-DeploymentQuitCapability {
    param([Parameter(Mandatory)][string]$Executable)
    # Read a linked, versioned marker without ever executing an unknown GUI.
    # A chunk overlap permits the marker to span a read boundary.
    $marker = 'ScreenWise.GracefulQuit.v1'
    $stream = [IO.File]::OpenRead((Convert-DeploymentNativePath $Executable))
    try {
        $buffer = New-Object byte[] 65536
        $tail = ''
        while (($count = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
            $chunk = $tail + [Text.Encoding]::ASCII.GetString($buffer, 0, $count)
            if ($chunk.Contains($marker)) { return $true }
            $tail = $chunk.Substring([Math]::Max(0, $chunk.Length - $marker.Length + 1))
        }
        return $false
    } finally { $stream.Dispose() }
}

function Get-DeploymentSourceState {
    param([Parameter(Mandatory)][string]$Repository, [Parameter(Mandatory)][DateTime]$BuiltUtc)
    # Compare a prebuilt GUI with the files that feed it (Rust crates, frontend and
    # the embedded Pi extension). Commits do not touch file times, so only edits,
    # checkouts and deletions after the build count. Never reads file contents.
    $ErrorActionPreference = 'Continue'
    $inputs = @('apps/screenpipe-app-tauri', 'crates', 'scripts/windows/deployment/pi', 'Cargo.toml', 'Cargo.lock')
    $unknown = [pscustomobject]@{ commit = $null; uncommitted_inputs = $null; changed_since_build = $null;
        stale = $null; examples = @() }
    $commit = try { @(& git -C $Repository rev-parse --verify HEAD 2>$null)[0] } catch { $null }
    if ($LASTEXITCODE -ne 0 -or !$commit) { return $unknown }
    $files = @(& git -C $Repository -c core.quotePath=false ls-files --cached --others --exclude-standard -- @inputs 2>$null)
    $deleted = @(& git -C $Repository -c core.quotePath=false ls-files --deleted -- @inputs 2>$null)
    $dirty = @(& git -C $Repository status --porcelain=v1 --untracked-files=all -- @inputs 2>$null)
    if ($LASTEXITCODE -ne 0) { return $unknown }
    $built = $BuiltUtc.ToUniversalTime()
    $changed = @($deleted) + @($files | Where-Object { $_ -notin $deleted } | Where-Object {
        $item = Get-Item -LiteralPath (Join-Path $Repository $_) -Force -ErrorAction SilentlyContinue
        !$item -or $item.LastWriteTimeUtc -gt $built
    })
    [pscustomobject]@{ commit = "$commit".Trim(); uncommitted_inputs = $dirty.Count;
        changed_since_build = $changed.Count; stale = $changed.Count -gt 0; examples = @($changed | Select-Object -First 5) }
}

function Get-DeploymentProcesses {
    param([Parameter(Mandatory)][string]$BinaryDirectory)
    $all = @(Get-CimInstance Win32_Process -OperationTimeoutSec 5 -ErrorAction Stop)
    # ExecutablePath may be unavailable for an unrelated protected or exiting
    # process. Name alone cannot establish that it belongs to this private
    # deployment, so only a resolved path beneath BinaryDirectory is ownership
    # evidence. A deployed executable still open at publication prevents the
    # directory replacement; never infer ownership from a matching filename.
    return @($all | Where-Object { $_.ExecutablePath -and
        $_.ExecutablePath.StartsWith($BinaryDirectory + '\', [StringComparison]::OrdinalIgnoreCase) })
}

function Invoke-DeploymentQuitRequest {
    param([string]$Executable, [uint32]$TargetProcessId, [int]$TimeoutMilliseconds)
    if ($Executable.Contains('"')) { throw 'Invalid graceful-quit executable path.' }
    $psi = [Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $Executable
    $psi.Arguments = '--screenwise-quit {0} "{1}"' -f $TargetProcessId, $Executable
    $psi.WorkingDirectory = Split-Path -Parent $Executable
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    # Quit-only dispatch happens before runtime/session initialization in the app.
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $psi
    try {
        if (!$process.Start()) { throw 'Could not dispatch the graceful-quit request.' }
        if (!$process.WaitForExit($TimeoutMilliseconds)) {
            throw 'Graceful-quit client timed out. No process was killed; installed files were not replaced.'
        }
        if ($process.ExitCode -ne 0) {
            throw "Graceful-quit request failed (exit $($process.ExitCode)). Installed files were not replaced."
        }
    } finally { $process.Dispose() }
}

function Get-DeploymentProcessHandle {
    param([uint32]$TargetProcessId)
    $process = [Diagnostics.Process]::GetProcessById([int]$TargetProcessId)
    try { $null = $process.Handle; return $process }
    catch { $process.Dispose(); throw }
}

function Test-DeploymentProcessStartTime {
    param([DateTime]$NativeTime, [DateTime]$CimTime)
    # Win32_Process DMTF datetimes truncate native 100ns ticks to microseconds.
    $ticks = $NativeTime.ToUniversalTime().Ticks
    return ($ticks - ($ticks % 10)) -eq $CimTime.ToUniversalTime().Ticks
}

function Stop-DeploymentInstance {
    param([Parameter(Mandatory)]$Manifest, [ValidateRange(1,300)][int]$TimeoutSeconds = 60,
        [switch]$PrepareOnly)
    $active = @(Get-DeploymentProcesses $Manifest.binary_directory)
    if (!$active.Count) { return }
    if ($PrepareOnly) { throw '-PrepareOnly never stops a running app. Quit the deployed instance from its tray before preparing files.' }
    $gui = @($active | Where-Object { $_.ExecutablePath -ieq $Manifest.gui_executable })
    if ($gui.Count -ne 1) { throw 'Expected exactly one owned deployed GUI to request graceful shutdown. Quit remaining deployed processes manually; no process was killed.' }
    if (!$Manifest.PSObject.Properties['graceful_quit_protocol'] -or
        $Manifest.graceful_quit_protocol -cne 'ScreenWise.GracefulQuit.v1' -or
        !$Manifest.PSObject.Properties['gui_sha256'] -or $Manifest.gui_sha256 -notmatch '^[0-9A-Fa-f]{64}$') {
        throw 'The installed version has no verified graceful-quit capability. Bootstrap requires one last manual tray Quit, then rerun deployment. No command was sent.'
    }
    $recordedGui = @($Manifest.files | Where-Object { $_.path -ieq $Manifest.gui_executable })
    if ($recordedGui.Count -ne 1) { throw 'Installed GUI integrity metadata is missing or ambiguous; no quit command was sent.' }
    Assert-DeploymentFiles ([pscustomobject]@{files=$recordedGui})
    if ((Get-FileHash -LiteralPath $Manifest.gui_executable -Algorithm SHA256).Hash -ine $Manifest.gui_sha256 -or
        !(Test-DeploymentQuitCapability $Manifest.gui_executable)) {
        throw 'Installed GUI graceful-quit capability/integrity differs from its manifest; no command was sent.'
    }
    $target = $gui[0]
    if (!$target.CreationDate -or [uint32]$target.ProcessId -eq 0) { throw 'Installed GUI process identity is incomplete; no quit command was sent.' }
    # Recheck PID, executable and creation identity after capability inspection.
    $current = @(Get-DeploymentProcesses $Manifest.binary_directory)
    $same = @($current | Where-Object { $_.ProcessId -eq $target.ProcessId -and
        $_.ExecutablePath -ieq $target.ExecutablePath -and $_.CreationDate -eq $target.CreationDate })
    if ($same.Count -ne 1) { throw 'Installed GUI changed during shutdown preflight; rerun deployment. No command was sent.' }
    $handle = Get-DeploymentProcessHandle ([uint32]$target.ProcessId)
    try {
        if (!(Test-DeploymentProcessStartTime $handle.StartTime ([DateTime]$target.CreationDate))) {
            throw 'Installed GUI process handle identity changed; no quit command was sent.'
        }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        Write-Host "Requesting graceful shutdown of deployed ScreenWise (PID $($target.ProcessId)); timeout ${TimeoutSeconds}s."
        Invoke-DeploymentQuitRequest $Manifest.gui_executable ([uint32]$target.ProcessId) ($TimeoutSeconds * 1000)
        do {
            if ($timer.Elapsed.TotalSeconds -ge $TimeoutSeconds) {
                throw 'Graceful shutdown timed out. No process was killed; installed files were not replaced. Use tray Quit and retry.'
            }
            $remaining = @(Get-DeploymentProcesses $Manifest.binary_directory)
            if ($timer.Elapsed.TotalSeconds -ge $TimeoutSeconds) {
                throw 'Graceful shutdown timed out while verifying deployed processes. No process was killed; installed files were not replaced.'
            }
            if (!$remaining.Count) {
                if (!$handle.HasExited -or $handle.ExitCode -ne 0) {
                    throw 'Installed GUI reported failed graceful cleanup or an unconfirmed exit. Installed files were not replaced.'
                }
                return
            }
            if ($timer.Elapsed.TotalSeconds -ge $TimeoutSeconds) {
                throw 'Graceful shutdown timed out with deployed processes still running. No process was killed; installed files were not replaced. Use tray Quit and retry.'
            }
            Start-Sleep -Milliseconds 200
        } while ($true)
    } finally { $handle.Dispose() }
}

function Assert-DeploymentDataConfiguration {
    param([string]$DataDirectory, [int]$Port, [string]$PrivateRoot)
    $storePath = Assert-DeploymentPath (Join-Path $DataDirectory 'store.bin') $PrivateRoot
    if (Test-Path -LiteralPath $storePath) {
        # Configuration only: never open captured records or media.
        $store = Get-Content -Raw -LiteralPath $storePath | ConvertFrom-Json
        if ($store.settings.dataDir -ine $DataDirectory -or [int]$store.settings.port -ne $Port) {
            throw 'Saved GUI data directory or port differs from this deployment. Resolve the settings explicitly.'
        }
    } elseif ((Test-Path -LiteralPath $DataDirectory) -and
        @(Get-ChildItem -LiteralPath $DataDirectory -Force -ErrorAction Stop).Count) {
        throw 'Nonempty recording directory has no GUI settings. Refusing to initialize over existing data.'
    }
}

function New-DeploymentStaging {
    param([string]$BinaryDirectory, [object[]]$Copies)
    $staging = "$BinaryDirectory-staging-$([Guid]::NewGuid().ToString('N'))"
    $null = New-Item -ItemType Directory -Path $staging
    foreach ($copy in $Copies) {
        if ($copy.Name -notmatch '^[a-zA-Z0-9_.-]+$' -or $copy.Name -in @('.', '..')) {
            throw 'Invalid deployed file name.'
        }
        Copy-Item -LiteralPath $copy.Source -Destination (Join-Path $staging $copy.Name) -Recurse -ErrorAction Stop
    }
    return $staging
}

function Publish-DeploymentFiles {
    param([string]$BinaryDirectory, [object[]]$Copies, [string[]]$ActiveExecutables = @(), [string]$StagingDirectory)
    # Caller inventories exact process paths immediately before publication.
    foreach ($active in $ActiveExecutables) {
        if ($active -and $active.StartsWith($BinaryDirectory + '\', [StringComparison]::OrdinalIgnoreCase)) {
            throw 'Quit the deployed ScreenWise instance from its tray before updating.'
        }
    }
    $staging = $StagingDirectory
    if (!$staging) { $staging = New-DeploymentStaging $BinaryDirectory $Copies }
    if ((Split-Path -Parent $staging) -ine (Split-Path -Parent $BinaryDirectory) -or
        !(Split-Path -Leaf $staging).StartsWith((Split-Path -Leaf $BinaryDirectory) + '-staging-', [StringComparison]::Ordinal) -or
        (Get-Item -LiteralPath $staging -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Invalid deployment staging directory.'
    }
    $backup = "$BinaryDirectory-previous-$([Guid]::NewGuid().ToString('N'))"
    $hadPrevious = Test-Path -LiteralPath $BinaryDirectory
    if ($hadPrevious) { Move-Item -LiteralPath $BinaryDirectory -Destination $backup -ErrorAction Stop }
    try { Move-Item -LiteralPath $staging -Destination $BinaryDirectory -ErrorAction Stop }
    catch {
        if ($hadPrevious -and !(Test-Path -LiteralPath $BinaryDirectory)) {
            Move-Item -LiteralPath $backup -Destination $BinaryDirectory -ErrorAction Stop
        }
        throw
    }
    # Keep the complete old runtime until publication succeeds so failure recovery
    # above can restore it. Archives retain application binaries/assets only;
    # third-party runtime binaries must be reprovisioned for a manual rollback.
    if ($hadPrevious) {
        foreach ($name in @('bun.exe', 'ffmpeg.exe', 'ffprobe.exe', 'libopenblas.dll', 'onnxruntime.dll')) {
            $file = Join-Path $backup $name
            if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file -ErrorAction Stop }
        }
        Write-Verbose "Previous application binaries/assets retained (third-party binaries excluded): $backup"
    }
}

function Set-DeploymentUiaComparisonMode {
    param(
        [Parameter(Mandatory)][Diagnostics.ProcessStartInfo]$StartInfo,
        [Parameter(Mandatory)][ValidateSet('PrivacyAndText', 'PrivacyOnly')][string]$Mode
    )
    $StartInfo.EnvironmentVariables.Remove('SCREENWISE_UIA_PRIVACY_ONLY')
    if ($Mode -eq 'PrivacyOnly') {
        $StartInfo.EnvironmentVariables['SCREENWISE_UIA_PRIVACY_ONLY'] = '1'
    }
}

function Invoke-DeploymentStartup {
    param([Parameter(Mandatory)][string]$StartupScript, [Parameter(Mandatory)][string]$ManifestPath,
        [hashtable]$StartupArguments = @{})
    # The startup launcher owns every preflight and only launches after all pass.
    # Do not change firewall rules or bypass its checks when updating an installation.
    try { & $StartupScript -ManifestPath $ManifestPath @StartupArguments }
    catch {
        throw "Deployment files are prepared, but startup checks/launch failed. No firewall rules were changed. Resolve the reported prerequisite and rerun Start-ScreenWise.ps1. $($_.Exception.Message)"
    }
}

# Launcher record: tells a GUI started outside Start-ScreenWise.ps1 that this
# machine has a deployment, so it enters its non-recording safe state and can
# relaunch through the launcher. Keep the location, schema and fields in step
# with apps/screenpipe-app-tauri/src-tauri/src/launch_profile.rs.
$script:DeploymentLaunchMarkerSchema = 'screenwise.launch-marker.v1'
$script:DeploymentLaunchProfileVariable = 'SCREENWISE_LAUNCH_PROFILE'

function Get-DeploymentLaunchMarkerPath {
    param([string]$LocalAppData = [Environment]::GetFolderPath('LocalApplicationData'))
    if (!$LocalAppData -or ![IO.Path]::IsPathRooted($LocalAppData)) {
        throw 'The per-user local application data folder could not be resolved; no launcher record was written.'
    }
    Join-Path (Join-Path $LocalAppData 'ScreenWise') 'launch-marker.json'
}

# Writes only what a relaunch needs: the start script and manifest paths.
function Write-DeploymentLaunchMarker {
    param([Parameter(Mandatory)][string]$StartScript, [Parameter(Mandatory)][string]$ManifestPath,
        [string]$MarkerPath = (Get-DeploymentLaunchMarkerPath))
    $StartScript = [IO.Path]::GetFullPath($StartScript)
    $ManifestPath = [IO.Path]::GetFullPath($ManifestPath)
    if ((Split-Path -Leaf $StartScript) -ne 'Start-ScreenWise.ps1') { throw 'The launcher record must name Start-ScreenWise.ps1.' }
    if ([IO.Path]::GetExtension($ManifestPath) -ne '.json') { throw 'The launcher record must name a JSON deployment manifest.' }
    $directory = Split-Path -Parent $MarkerPath
    if (Test-Path -LiteralPath $directory) {
        if ((Get-Item -LiteralPath $directory -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw 'The launcher record folder is a filesystem link; no launcher record was written.'
        }
    } else { $null = New-Item -ItemType Directory -Path $directory }
    $json = [ordered]@{ schema = $script:DeploymentLaunchMarkerSchema; start_script = $StartScript
        manifest_path = $ManifestPath } | ConvertTo-Json -Compress
    # Write beside the record, then replace it, so a reader never sees a partial file.
    $temporary = "$MarkerPath.tmp"
    [IO.File]::WriteAllText($temporary, $json, [Text.UTF8Encoding]::new($false))
    Move-Item -LiteralPath $temporary -Destination $MarkerPath -Force
}

# The GUI child records that it was started by this launcher.
function Set-DeploymentLaunchProfile {
    param([Parameter(Mandatory)][Diagnostics.ProcessStartInfo]$StartInfo)
    $StartInfo.EnvironmentVariables[$script:DeploymentLaunchProfileVariable] = 'deployment'
}

Export-ModuleMember -Function Get-DeploymentLaunchMarkerPath, Write-DeploymentLaunchMarker, Set-DeploymentLaunchProfile, Assert-DeploymentPath, ConvertTo-DeploymentProcessList, Set-DeploymentKeyboardRelaxations, Set-DeploymentEnteredTextCapture, Assert-DeploymentBackupDirectory, Get-DeploymentRemoteAddresses, Get-DeploymentRules,
    Get-DeploymentRuleIfPresent, Assert-DeploymentRule, Assert-DeploymentFiles, Assert-DeploymentPiRuntime,
    Read-DeploymentManifest, Publish-DeploymentFiles, Invoke-DeploymentStartup, Set-DeploymentUiaComparisonMode, New-DeploymentStaging,
    Test-DeploymentQuitCapability, Get-DeploymentSourceState, Get-DeploymentProcesses, Stop-DeploymentInstance, Assert-DeploymentDataConfiguration
