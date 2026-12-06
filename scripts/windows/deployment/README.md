# Local Windows deployment

## TLDR

From the repository root, run:

```powershell
# Reuse built release-local binaries and start when all checks pass.
& .\scripts\windows\deployment\Deploy-ScreenWise.ps1
```

For the first update from a version without graceful-quit support, **Quit from
the tray once**, then run the command above. Closing the window leaves the app
running. Later normal deployments request graceful shutdown automatically after
validating ownership, configuration and the prepared candidate.

For first-time firewall preparation, or to stage without capture, use
`Deploy-ScreenWise.ps1 -PrepareOnly`. This mode neither requests shutdown nor
starts the app; manually quit a running installation before using it. If startup
reports missing rules, run
`Set-ScreenWiseDeploymentFirewall.ps1` explicitly in elevated PowerShell, then
run `Start-ScreenWise.ps1 -PreflightOnly` and `Start-ScreenWise.ps1` from ordinary
PowerShell after confirming the rule output.

Leave Ollama running on loopback with `ministral-3` already installed. Pi is
included with read-only recording retrieval; its built-in shell/file tools are
off unless `SCREENWISE_PI_FULL_TOOLS=1` is set, and the launcher never passes that
variable. Start the app only through `Start-ScreenWise.ps1` (deployment and
`-RegisterStartup` use it); any other start shows a notice and does not record
([details](#starting-outside-the-launcher)).
Data and chats persist in `.local/production-data`. Quit using the tray.
Later GUI updates can use `Deploy-ScreenWise.ps1 -Build`, which builds the desktop
application and reuses the existing CLI artifact. Use `-BuildScope DesktopAndCli`
when the standalone CLI recorder also needs updating. Startup at login is opt-in
with `-RegisterStartup`. Nothing downloads unless you explicitly request
`-ProvisionPi` for a missing package. Full details follow.

To see the API evidence DigiTrack could retrieve, while ScreenWise is running,
use PowerShell 7:

```powershell
pwsh -NoProfile -File .\scripts\windows\evidence-review\Export-ScreenWiseEvidence.ps1 `
  -Start '2026-10-06T10:00:00+11:00' -End '2026-10-06T10:30:00+11:00' `
  -IncludeFrameContext
```

Open the printed output directory's `index.html` locally. JSON files retain the
records and source references; incomplete retrieval is flagged. This makes no
model calls or uploads. [Exporter options and limits](../evidence-review/README.md).

---

## Full deployment guide

`Deploy-ScreenWise.ps1` prepares a persistent developer installation from the
selected build outputs, separate from Cargo build directories. The default is
`release-local`; use `-BuildProfile release` to select an explicitly requested
full release candidate. It is not
an installer or a claim of production readiness. See the repository README and
validation register for the experimental/support boundaries.

From the repository root in ordinary PowerShell:

```powershell
& .\scripts\windows\deployment\Deploy-ScreenWise.ps1 -PlanOnly
& .\scripts\windows\deployment\Deploy-ScreenWise.ps1
```

By default this reuses already-built `release-local` artifacts and automatically
starts the installed version only after the startup launcher accepts all checks. It copies the GUI,
recorder, Bun, FFmpeg/FFprobe, native DLLs and GUI assets to
`.local/deployment/release`. It reuses the private WebView2 directory from the
existing `.local/gui-trial-runtime/runtime.json`, without copying it. Required
artifacts must have been explicitly provisioned; nothing is downloaded.
The deployed directory keeps its existing name for compatibility: the manifest
records the actual build profile. Switching profile preserves installed executable
paths, startup registration and firewall rule identities. Both legacy `release`
and new `release-local` manifests are accepted; there is no fallback to another
profile if an artifact is missing. Inspect `-PlanOnly` for the selected source paths.
Models are reused from the application's existing model stores, never copied.
Pi **is included** through an explicit shared package path, pinned to 0.75.4.
Deployment reuses the previous deployment's path, the versioned shared store
`.local/pi-runtimes/0.75.4/pi-agent`, or the single remaining provisioned package
under `.local/pi-execution-validation`. It never copies the package into each
data directory. Use `-PiRuntimePath` to select a package explicitly. Missing or
ambiguous runtimes fail before deployment; `-ProvisionPi` explicitly downloads
the pinned package once through the existing provisioner. App version/dependency
checks remain, and invalid explicit paths never fall back to another package.
Configuration, chats and sessions remain separate under the recording data root.
Treat the shared runtime as immutable; timestamp/size changes require redeployment.

The deployment mode gives Pi only the owned `screenwise_recordings` tool:
authenticated loopback GET queries for screen/UIA/OCR, elements, audio, input,
meetings/transcripts, frame context/metadata and safe notices. Requests require
explicit time bounds; raw media, arbitrary URLs, API mutations and built-in
bash/read/write/edit tools are unavailable. Captured content remains untrusted
evidence. [Tool scope and limits](pi/README.md) apply; retrieval may be partial.
Recording-only is the GUI's compiled default for every start; Pi's built-in tools
need `SCREENWISE_PI_FULL_TOOLS=1`, which the launcher removes from the GUI's
environment. The older `SCREENWISE_PI_RECORDING_TOOLS_ONLY=1` is still accepted
and still passed by the launcher, for GUIs built before this default.

Deployment starts the installed version automatically through `Start-ScreenWise.ps1`
after all existing firewall and startup checks pass. `-PrepareOnly` stages files
without checking startup prerequisites or starting capture. No deployment mode
creates or changes firewall rules. If startup fails, the newly prepared installation
remains available; the command reports the prerequisite failure. Resolve it and
run `Start-ScreenWise.ps1` rather than rebuilding or redeploying.

### Starting outside the launcher

The data folder, port, WebView2 runtime and Pi settings reach the GUI only
through `Start-ScreenWise.ps1`. Every deployment (including `-PrepareOnly`)
writes a small per-user launcher record,
`%LOCALAPPDATA%\ScreenWise\launch-marker.json`, holding only the start script and
manifest paths. The launcher sets `SCREENWISE_LAUNCH_PROFILE=deployment` for the
GUI it starts. When the GUI starts:

- with that variable: it starts normally;
- with the launcher record but without the variable (taskbar, Start menu,
  Explorer, or a `screenpipe://` link while the app is closed), or with an
  unreadable or malformed record, or with any other value of the variable: it
  enters a safe state. It starts no screen, audio, input or accessibility
  capture, no local API server and no Pi, creates no data folder, settings store
  or log file, and removes the app's own autostart entry (for this build,
  `screenpipe - Development`) if present; the launcher's
  `ScreenWiseLocalDeployment` entry is not touched. It shows "ScreenWise was started outside its launcher, so it is not
  recording" with **Relaunch with launcher** and **Quit**. Relaunch starts a
  hidden Windows PowerShell that waits for this process to exit and then runs the
  recorded `Start-ScreenWise.ps1 -ManifestPath <manifest>`; a launcher failure is
  shown in a message box. With an unreadable record only **Quit** is offered.
  Either way the process then exits;
- with neither: a plain developer machine; behaviour is unchanged.

A start outside the launcher does not register `screenpipe://`; the registration
from the last normal start stays, so a link opened while the app is closed lands
in the safe state. The relaunch runs the recorded start script with Windows
PowerShell (`System32\WindowsPowerShell\v1.0\powershell.exe`) and
`-ExecutionPolicy RemoteSigned` for that process only; a failure shows a fixed
message without paths. No script removes the launcher record; delete it
by hand to return a machine to developer behaviour. The GUI trial harness
(`Start-ScreenWiseGuiTrial.ps1`) does not set the variable, so on a machine with
a launcher record its runs also land in the safe state. These paths have unit and
script checks only; a taskbar start and a cold deep-link start have not yet been
checked live.
The first deployment creates a unique group for nine exact executable paths:
six ScreenWise/runtime executables and the installed Ollama app, server and model
runner. Existing Ollama rules remain; new deployment rules do not replace them.
Existing rules for Cargo build outputs do not cover deployed executables.
In **elevated PowerShell**, install the new rules:

```powershell
& .\scripts\windows\deployment\Set-ScreenWiseDeploymentFirewall.ps1
```

Inspect the printed rules and confirm all nine are found in ActiveStore before
launching. The script blocks remote IPv4 outside 127.0.0.0/8 and IPv6 outside
::1, for all protocols/profiles; loopback remains available. It refuses conflicting
same-name rules. Valid existing rules are verified without replacement. A failed
installation rolls back only rules created by that invocation.

Then in **ordinary PowerShell**:

```powershell
& .\scripts\windows\deployment\Start-ScreenWise.ps1 -PreflightOnly
& .\scripts\windows\deployment\Start-ScreenWise.ps1
```

Keystroke drop alerts (temporary diagnostic, off by default) are enabled for one
run only with `-DropAlerts` (optionally `-DropAlertThreshold <T>` and
`-DropAlertKeys <N>`), given to this launcher or to `Deploy-ScreenWise.ps1`
(which passes them to the start it performs and records them nowhere); see
[capture decision metadata](../../../docs/CAPTURE_PRIVACY.md)
for what the notifications show and their privacy trade-off. With alerts on, the
app registers its notification identity under the current user's
`Software\Classes\AppUserModelId` (once; it is kept), without which Windows
discards the notifications of this unpackaged build.

The launcher verifies runtime file sizes/timestamps, exact active rules, enabled
firewall profiles, an unused API port, local audio models and the pinned Pi
package before capture. Ollama must be running only on loopback port 11434, with
the local `ministral-3` model present. Neither Ollama nor its model is downloaded
or started implicitly. Its API/data/model stores remain those already configured.
Metadata comparison follows the owner's local update preference; it is not
cryptographic tamper detection. The production API port defaults to **31579**.
Bearer authentication remains enabled. Capture uses all monitors, default audio,
local Parakeet transcription, keyboard and clipboard capture, PII redaction,
DRM pause and lock suppression. Firefox and Excel exclusions are seeded on first
launch; change initial patterns with deployment's `-IgnoredWindow` option.
Subsequent launches preserve GUI settings and records. Do not remove exclusions
for a password manager merely to obtain more evidence.

Data, chats, SQLite stores and diagnostic logs persist in `.local/production-data`.
This is separate from deployed binaries and trial directories. Quit through the
tray for clean shutdown. Closing the launch PowerShell does not stop the GUI.
The launcher itself is not the trial harness: it does not continuously sample
processes/endpoints or generate a full trial audit. Existing application safe
status/logging and crash markers remain; absence of a warning does not establish
complete capture or firewall enforcement. A scoped live deployment check remains
necessary before claiming runtime validation of these new paths.

To rebuild and update later:

```powershell
& .\scripts\windows\deployment\Deploy-ScreenWise.ps1 -Build
# When standalone screenpipe.exe changes too:
& .\scripts\windows\deployment\Deploy-ScreenWise.ps1 -Build -BuildScope DesktopAndCli
```

Without `-Build`, the script deploys the existing GUI artifact. It refuses a GUI
that lacks the graceful-quit marker, and warns (without refusing) when any file
feeding the GUI (`apps/screenpipe-app-tauri/`, `crates/`, the embedded
`scripts/windows/deployment/pi/` extension, `Cargo.toml`/`Cargo.lock`) was edited,
checked out, added or deleted after that artifact was built; rerun with `-Build`
then. `deployment.json` records `source_commit`, `source_uncommitted_inputs` and
`source_changed_since_gui_build` (null without git) as provenance.

`-Build` exports the frontend with provisioned Node/packages, skipping acquisition
prebuild hooks, and invokes the canonical locked/offline desktop build with the
selected `-BuildProfile` and `-PlanOnly`. `-BuildScope DesktopAndCli` also builds
the standalone CLI. After a manifest, lockfile, toolchain or build-launcher cache
change, the launcher refuses an unbaselined (cold) build; pass `-AllowColdCache`
with `-Build` once when that warm-up is expected. Desktop-only builds still require a provisioned CLI artifact
and native sidecars in the matching profile directory for deployment packaging;
the script does not silently replace or compile a missing one. Normal output shows
deployment milestones; `-Verbose` shows full build output and path details. A
failed build in normal mode prints the last 80 lines and path of its private
`.local/deployment/build-*.log`. The started GUI inherits the deploying shell's
console handles, so a caller that pipes the script's output (e.g. an agent's
background task) does not see it finish; run it as a separate process with output
redirected to files and wait for that process only. Full release builds are reserved for explicit
owner requests or inadequate local-profile performance;
ordinary deployment does not require them. Dependency provisioning is
separate. Normal updates request shutdown through the installed app's existing
single-instance IPC and wait for the intended GUI and installed helpers to exit.
Unsupported capability, rejected requests, failed cleanup or timeout abort the
update without force-killing processes or replacing in-use binaries. Existing
data and previous application binaries/assets are retained. After
a successful replacement, `release-previous-*` archives exclude `bun.exe`,
`ffmpeg.exe`, `ffprobe.exe`, `libopenblas.dll` and `onnxruntime.dll`. Failed
replacement restores the complete previous runtime; manual rollback from a
retained archive requires separately provisioning those third-party binaries.
To reuse the
installation at Windows login, explicitly pass `-RegisterStartup`; it registers
the same launcher (`ScreenWiseLocalDeployment`) under your HKCU Run key, using the console
PowerShell executable that ran deployment. It refuses a restricted/AllSigned
policy rather than changing policy or silently bypassing it. `-Launch` remains a compatibility alias for the default automatic startup; it cannot
be combined with `-PrepareOnly`. Startup
requires this checkout and its reused WebView2 directory to remain in place.

To remove **only this deployment's rules**, use elevated PowerShell:

```powershell
& .\scripts\windows\deployment\Set-ScreenWiseDeploymentFirewall.ps1 -Remove
```

The script verifies the expected identities before removal and absence afterward.
It does not reset Windows Firewall or delete other groups. The launcher refuses
to start until its rules are installed again. All generated/private state stays
under `.local/`; none belongs in a public commit.

Background synthetic regression checks (no recording, firewall mutation, startup
registration, model downloads or GUI launch):

```powershell
& .\scripts\windows\deployment\Test-ScreenWiseDeployment.ps1
```

## Graceful shutdown during updates

`-PlanOnly` returns the intended mode and source paths without building, staging,
requesting shutdown, registering startup or launching an app. `-PrepareOnly`
validates and stages an installation but refuses running installed processes;
it neither shuts down an existing app nor invokes startup. Normal deployment
performs candidate and ownership checks before requesting shutdown, then retains
the existing publication, rollback and automatic-start flow. Startup still owns
the firewall, authentication, runtime-integrity, model and port checks.

Support requires matching protocol metadata and a SHA-256 recorded by deployment,
plus the exact `ScreenWise.GracefulQuit.v1` marker read from the installed
executable. An unsupported executable is never launched to probe it. The supported
client invocation is
`screenpipe-app.exe --screenwise-quit <PID> <absolute-installed-exe>`.
It runs before logging, Tauri, stores, models or recording initialization. A
missing or mismatched target fails without starting a replacement session.
The request validates the PID and executable identity and uses the existing
Windows single-instance window transport with a bounded send; it opens no new
network listener and does not focus the app. Tray Quit and external Quit share
one idempotent recording/server cleanup path. Deployment separately waits for
process exit and requires successful cleanup before publishing the candidate.
The shutdown deadline defaults to 60 seconds; use `-ShutdownTimeoutSeconds`
(1–300) for an explicit bounded override. A staged candidate may remain beside
the installation after an aborted update; no running installation is replaced.
An accepted shutdown can still finish after deployment times out; the timeout
aborts the update and does not cancel cleanup. Missing session markers or known
cleanup failures are treated as unsuccessful external shutdown.

The legacy installed version needs one final manual **tray Quit**. If deployment
reports unsupported graceful shutdown, quit it manually and rerun the same
deployment command. Do not pass control flags to that legacy executable.
Synthetic checks cover decisions and transport fixtures; real installed shutdown
and subsequent capture startup still require a separately authorised deployment.

## Sensitive diagnostics option

This local deployment batch defaults `-SensitiveDebugLogging $true` for the owner's
requested diagnostic period. It records the boolean in the deployment manifest;
startup enables `SCREENWISE_SENSITIVE_DEBUG=1` only for the GUI child process.
Use `-SensitiveDebugLogging $false` when preparing a deployment to turn it off.
Older manifests without the option remain off, and startup removes any inherited
opt-in before applying the manifest. This does not edit settings in a running app.
Sensitive diagnostics are separate from ordinary safe notices and logs; they may
contain private decision context and must not be published. See
[the sensitive diagnostics guide](../../../docs/CAPTURE_PRIVACY.md#sensitive-decision-diagnostics-2026-10-09) for storage and limits.
Preparation here does not start a diagnostic capture or inspect existing captures.

## Keyboard privacy relaxations (owner-authorised, default off)

`-UiaPasswordStateUnsupportedProcesses` and `-UiaFocusWithoutKeyboardFocusProcesses`
each take `none` (the default), `all`, or a comma-separated list of executable
basenames. For a listed process, the first treats a UIA IsPassword value that the
provider reports as unsupported as non-password; the second accepts a focused element
without HasKeyboardFocus while still requiring an explicit IsPassword. Each replaces
only its own check: native focus, process ownership, exclusions, rechecks and pause
gates still apply, the two never combine for one probe, and admissions under either
are labelled in diagnostics. Each deployment states the lists explicitly (they are not
carried over); they are normalised and validated, recorded in the manifest, and
startup passes only manifest values to the GUI child, removing inherited ones. Both
reduce a privacy check for the listed processes, so list only processes the owner has
approved.

`-EnteredTextRelaxedProcesses` (same format and handling, default `none`) lists the
relaxed processes whose decisions may also authorise entered-text reads
(`enteredTextCapture`; see [entered-text capture](../../../docs/ENTERED_TEXT_CAPTURE.md)).
A read takes a whole field or paragraph, not one key, so a decision made under either
relaxation reads nothing unless its process is also on this list.

`-EnteredTextCapture` (default off) turns entered-text capture on for this
deployment: it is recorded in the manifest, and startup passes
`SCREENWISE_ENTERED_TEXT_CAPTURE=1` to the GUI child only when the manifest says so
(an inherited value is removed). It adds to the `enteredTextCapture` setting and can
never turn that setting off. Like the lists, it is stated explicitly at each
deployment.

## Firewall scope: what the deployment rules do not cover

`Set-ScreenWiseDeploymentFirewall.ps1` blocks non-loopback outbound traffic
**of the listed executables only** — the GUI, recorder, Bun, FFmpeg/FFprobe,
WebView2 and, when deployed, Ollama and its model runner. That scope does not
cover bytes leaving the machine through a Windows system service acting on one
of those executables' behalf rather than the executable itself:

- A UNC path (`\\host\share\x`) is opened by the kernel SMB redirector, not by
  `screenpipe.exe` or `screenpipe-app.exe`. The redirector is a system
  component; a per-executable outbound block does not see or stop its traffic.
  Opening a UNC path this way also presents the signed-in user's Windows
  credentials to that host.
- A WebDAV path (`\\host@SSL\DavWWWRoot\...`) is opened by the WebClient
  service for the same reason: the firewall rule names an executable, and this
  traffic is not that executable's.

A firewall rule scoped to an executable cannot block a different OS component
making the connection on that executable's behalf.

**Mitigation lives in the application, not the firewall.** Destinations and
media paths the local API accepts — backup destinations, export output paths,
media read/validate/merge paths — are resolved against an allowlist of local
directories before use, and UNC, WebDAV and device-namespace forms are
rejected outright regardless of what the firewall can see. `backup_directory`
in the deployment manifest (passed through to the GUI as
`SCREENWISE_BACKUP_DIR`) is the one way an owner can permit one additional
local directory outside the default `backups` folder — for example a
directory on another disk — without widening that check to arbitrary paths;
it is still rejected if it is a network/WebDAV/device path form, a
network-mapped drive, inside the deployed binary directory, or on a drive
that does not exist.
`Deploy-ScreenWise.ps1` does not yet accept or preserve this field: it rewrites
the manifest on every deployment, so a manually added `backup_directory` must
be re-added after each deployment (otherwise backups fall back to the default
folder). A deployment parameter that carries it forward is outstanding.
This narrows one specific channel — paths handed to the local API — and
nothing more. It does not change what the firewall rule itself can see, it is
not validated here by a live test, and it is not a claim that data cannot
leave the machine some other way.

## Prompt Parakeet transcription

New deployment stores use `transcriptionMode: "realtime"` with the existing
Parakeet engine and 30-second audio chunks. Completed chunks are processed during
calls as well as outside audio sessions. Parakeet inference shares the existing
model mutex; this does not enable the separate live-meeting provider or add a
second model. Longer audio is still split into 30-second inference windows.

Existing stores keep their explicit settings. To select this behaviour in an
existing deployment, turn **Batch Transcription** off in Recording settings;
the existing settings flow applies the change through a recording restart.
Keep Parakeet, the 30-second duration and the disabled live-meeting provider.
Do this at an agreed interruption point, after deploying the recovery change.
Editing a running application's `store.bin` directly is not part of this procedure.

Both realtime and batch modes own the same durable recovery worker. It skips
active audio sessions, considers unfinished chunks older than ten minutes and
waits two minutes between sweeps. The ten-minute threshold affects fallback
recovery, not the normal realtime attempt. Existing stop/restart ownership,
privacy checks, candidate limits and model serialization remain in place.
This deliberately adds no adaptive CPU policy, larger batches or new queue.

The worker lifecycle regression exercises both modes without hardware capture or
model loading when run. Live call quality, CPU peaks and end-to-end transcript latency
require a freshly authorised representative call; compilation is not that evidence.
