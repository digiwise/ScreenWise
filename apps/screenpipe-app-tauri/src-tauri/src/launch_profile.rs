//! Launch profile: whether this desktop process was started by the deployment
//! launcher (`Start-ScreenWise.ps1`), on a plain developer machine, or outside
//! the launcher on a machine that has a deployment.
//!
//! The decision is made once per process, here. Setup, every recording/API
//! server start, Pi and the single-instance handler ask this module instead of
//! reading the variable or the launcher record themselves.
//!
//! - `SCREENWISE_LAUNCH_PROFILE=deployment` (set by the launcher): normal start.
//! - No variable and no launcher record: a developer machine; normal start.
//! - A launcher record without the variable, an unreadable or malformed
//!   record, or any other variable value: the non-recording safe state.

use serde::Deserialize;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use tracing::{info, warn};

/// Set only by `Start-ScreenWise.ps1` for the GUI child it starts.
pub const LAUNCH_PROFILE_VARIABLE: &str = "SCREENWISE_LAUNCH_PROFILE";
/// The only accepted value of [`LAUNCH_PROFILE_VARIABLE`].
pub const DEPLOYMENT_PROFILE: &str = "deployment";

/// Written by `Deploy-ScreenWise.ps1`; keep these in step with
/// `Write-DeploymentLaunchMarker` in `scripts/windows/deployment/Deployment.psm1`.
const MARKER_SCHEMA: &str = "screenwise.launch-marker.v1";
const MARKER_DIRECTORY: &str = "ScreenWise";
const MARKER_FILE: &str = "launch-marker.json";
const MARKER_MAX_BYTES: u64 = 16 * 1024;
const START_SCRIPT_NAME: &str = "Start-ScreenWise.ps1";

/// Fixed, content-free notice shown in the safe state.
pub const SAFE_STATE_NOTICE: &str =
    "ScreenWise was started outside its launcher, so it is not recording.";
const SAFE_STATE_NO_RELAUNCH: &str = "The launcher record could not be read, so ScreenWise cannot relaunch itself. Start it with Start-ScreenWise.ps1.";
const RELAUNCH_FAILED: &str =
    "ScreenWise could not start its launcher. Start it with Start-ScreenWise.ps1.";
const RELAUNCH_BUTTON: &str = "Relaunch with launcher";
const QUIT_BUTTON: &str = "Quit";
const MAIN_TRAY_ID: &str = "screenpipe_main";

/// What the launcher record says is needed to relaunch properly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relaunch {
    pub start_script: PathBuf,
    pub manifest_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariableState {
    Absent,
    Deployment,
    /// Present with any other value (including empty or non-Unicode).
    Unexpected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkerState {
    Absent,
    Present(Relaunch),
    /// Unreadable, malformed, or its location could not be resolved.
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchProfile {
    /// No launcher record and no variable: behaviour is unchanged.
    Developer,
    /// Started by the deployment launcher.
    Deployment,
    /// Started outside the launcher on a deployed machine, or the state is
    /// unknown. Nothing is captured, served or written to a data folder.
    SafeState { relaunch: Option<Relaunch> },
}

impl LaunchProfile {
    pub fn is_safe_state(&self) -> bool {
        matches!(self, LaunchProfile::SafeState { .. })
    }

    /// Fixed reason code for logs.
    pub fn reason_code(&self) -> &'static str {
        match self {
            LaunchProfile::Developer => "developer",
            LaunchProfile::Deployment => "deployment_launcher",
            LaunchProfile::SafeState { .. } => "outside_launcher",
        }
    }
}

/// The single launch-profile decision.
pub fn decide(variable: VariableState, marker: MarkerState) -> LaunchProfile {
    match (variable, marker) {
        (VariableState::Deployment, _) => LaunchProfile::Deployment,
        (VariableState::Absent, MarkerState::Absent) => LaunchProfile::Developer,
        (_, MarkerState::Present(relaunch)) => LaunchProfile::SafeState {
            relaunch: Some(relaunch),
        },
        // Unexpected variable value or invalid record: fail closed.
        (_, _) => LaunchProfile::SafeState { relaunch: None },
    }
}

pub fn variable_state(value: Option<OsString>) -> VariableState {
    match value {
        None => VariableState::Absent,
        Some(value) if value.to_str() == Some(DEPLOYMENT_PROFILE) => VariableState::Deployment,
        Some(_) => VariableState::Unexpected,
    }
}

/// Fixed per-user location: `<LocalAppData>\ScreenWise\launch-marker.json`.
/// Uses the known-folder lookup, as the deploy script does.
pub fn marker_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|local| marker_path_in(&local))
}

fn marker_path_in(local_data: &Path) -> PathBuf {
    local_data.join(MARKER_DIRECTORY).join(MARKER_FILE)
}

/// Reads the launcher record. Only a missing file counts as absent; every
/// other failure is [`MarkerState::Invalid`].
pub fn read_marker(path: Option<&Path>) -> MarkerState {
    let Some(path) = path else {
        return MarkerState::Invalid;
    };
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return MarkerState::Absent,
        Err(_) => return MarkerState::Invalid,
    };
    // A link, directory or oversized file is not a launcher record.
    if !metadata.file_type().is_file() || metadata.len() > MARKER_MAX_BYTES {
        return MarkerState::Invalid;
    }
    let Ok(bytes) = std::fs::read(path) else {
        return MarkerState::Invalid;
    };
    if bytes.len() as u64 > MARKER_MAX_BYTES {
        return MarkerState::Invalid;
    }
    match String::from_utf8(bytes) {
        Ok(text) => parse_marker(&text),
        Err(_) => MarkerState::Invalid,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkerFile {
    schema: String,
    start_script: String,
    manifest_path: String,
}

pub fn parse_marker(text: &str) -> MarkerState {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Ok(file) = serde_json::from_str::<MarkerFile>(text) else {
        return MarkerState::Invalid;
    };
    if file.schema != MARKER_SCHEMA
        || file.start_script.contains('\0')
        || file.manifest_path.contains('\0')
    {
        return MarkerState::Invalid;
    }
    let start_script = PathBuf::from(file.start_script);
    let manifest_path = PathBuf::from(file.manifest_path);
    let script_named = start_script
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case(START_SCRIPT_NAME));
    let manifest_json = manifest_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
    if !plain_absolute(&start_script)
        || !plain_absolute(&manifest_path)
        || !script_named
        || !manifest_json
    {
        return MarkerState::Invalid;
    }
    MarkerState::Present(Relaunch {
        start_script,
        manifest_path,
    })
}

fn plain_absolute(path: &Path) -> bool {
    // A local drive path only (no UNC, device or verbatim prefix).
    let local_drive = !cfg!(windows)
        || matches!(
            path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), std::path::Prefix::Disk(_))
        );
    local_drive
        && path.is_absolute()
        && !path
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
}

static CURRENT: OnceLock<LaunchProfile> = OnceLock::new();

/// This process's launch profile, decided on first use and then fixed.
/// `main` calls it before any other startup work.
pub fn current() -> &'static LaunchProfile {
    CURRENT.get_or_init(|| {
        let variable = variable_state(std::env::var_os(LAUNCH_PROFILE_VARIABLE));
        let marker = read_marker(marker_path().as_deref());
        decide(variable, marker)
    })
}

/// Called at the start of every path that starts the recorder backend,
/// capture or Pi. Refuses in the safe state.
pub fn require_normal_start() -> Result<(), String> {
    start_gate(current())
}

fn start_gate(profile: &LaunchProfile) -> Result<(), String> {
    if profile.is_safe_state() {
        Err(SAFE_STATE_NOTICE.to_string())
    } else {
        Ok(())
    }
}

/// Safe-state setup. Setup calls this instead of its normal body and returns:
/// no data folder, settings store, log file, API server, capture, tray menu,
/// shortcuts or Pi. The app's own autostart entry is removed if present. The
/// user sees the fixed notice; the process exits after it is answered.
pub fn enter_safe_state(app: &tauri::AppHandle) {
    let relaunch = match current() {
        LaunchProfile::SafeState { relaunch } => relaunch.clone(),
        _ => return,
    };
    warn!(
        reason_code = current().reason_code(),
        relaunch_available = relaunch.is_some(),
        "ScreenWise started outside its launcher; recording, the local API and Pi were not started."
    );

    if let Some(tray) = app.tray_by_id(MAIN_TRAY_ID) {
        let _ = tray.set_visible(false);
    }

    {
        use tauri_plugin_autostart::ManagerExt;
        let autostart = app.autolaunch();
        if !matches!(autostart.is_enabled(), Ok(false)) && autostart.disable().is_err() {
            warn!("ScreenWise could not remove its own autostart entry in the safe state.");
        }
    }

    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    let app_for_result = app.clone();
    match relaunch {
        Some(relaunch) => {
            app.dialog()
                .message(SAFE_STATE_NOTICE)
                .title("ScreenWise")
                .kind(MessageDialogKind::Warning)
                .buttons(MessageDialogButtons::OkCancelCustom(
                    RELAUNCH_BUTTON.to_string(),
                    QUIT_BUTTON.to_string(),
                ))
                .show(move |relaunch_chosen| {
                    if !relaunch_chosen {
                        info!("Safe state closed without relaunch.");
                        crate::tray::request_quit(&app_for_result);
                        return;
                    }
                    match spawn_relaunch(&relaunch) {
                        Ok(()) => {
                            info!("Relaunch through the ScreenWise launcher requested.");
                            crate::tray::request_quit(&app_for_result);
                        }
                        Err(error) => {
                            warn!(kind = ?error.kind(), "ScreenWise could not start its launcher.");
                            let app_after_error = app_for_result.clone();
                            app_for_result
                                .dialog()
                                .message(RELAUNCH_FAILED)
                                .title("ScreenWise")
                                .kind(MessageDialogKind::Error)
                                .buttons(MessageDialogButtons::OkCustom(QUIT_BUTTON.to_string()))
                                .show(move |_| crate::tray::request_quit(&app_after_error));
                        }
                    }
                });
        }
        None => {
            app.dialog()
                .message(format!("{SAFE_STATE_NOTICE}\n\n{SAFE_STATE_NO_RELAUNCH}"))
                .title("ScreenWise")
                .kind(MessageDialogKind::Warning)
                .buttons(MessageDialogButtons::OkCustom(QUIT_BUTTON.to_string()))
                .show(move |_| crate::tray::request_quit(&app_for_result));
        }
    }
}

const RELAUNCH_START_SCRIPT_VARIABLE: &str = "SCREENWISE_RELAUNCH_START_SCRIPT";
const RELAUNCH_MANIFEST_VARIABLE: &str = "SCREENWISE_RELAUNCH_MANIFEST";
const RELAUNCH_WAIT_PID_VARIABLE: &str = "SCREENWISE_RELAUNCH_WAIT_PID";
const RELAUNCH_WAIT_PATH_VARIABLE: &str = "SCREENWISE_RELAUNCH_WAIT_PATH";

/// Fixed relaunch script. Paths and the PID arrive through environment
/// variables, so no recorded value is ever parsed as PowerShell. It waits for
/// this process to exit (the launcher refuses while a deployed process runs),
/// (by PID and executable path, so a reused PID is not waited on), then runs
/// the recorded launcher. A failure is shown in a fixed message box because
/// the window is hidden.
const RELAUNCH_SCRIPT: &str = r#"$ErrorActionPreference = 'Stop'
$startScript = $env:SCREENWISE_RELAUNCH_START_SCRIPT
$manifestPath = $env:SCREENWISE_RELAUNCH_MANIFEST
$waitPid = [int]$env:SCREENWISE_RELAUNCH_WAIT_PID
$waitPath = $env:SCREENWISE_RELAUNCH_WAIT_PATH
foreach ($name in @('SCREENWISE_RELAUNCH_START_SCRIPT', 'SCREENWISE_RELAUNCH_MANIFEST', 'SCREENWISE_RELAUNCH_WAIT_PID', 'SCREENWISE_RELAUNCH_WAIT_PATH')) {
    [Environment]::SetEnvironmentVariable($name, $null, 'Process')
}
try {
    $previous = Get-Process -Id $waitPid -ErrorAction SilentlyContinue
    if ($previous -and $previous.Path -ieq $waitPath -and !$previous.WaitForExit(120000)) {
        throw 'The ScreenWise process started outside the launcher did not exit.'
    }
    & $startScript -ManifestPath $manifestPath
} catch {
    $null = (New-Object -ComObject WScript.Shell).Popup('ScreenWise could not be started from its launcher. Start it from the launcher or redeploy.', 0, 'ScreenWise', 48)
    exit 1
}
"#;

#[cfg_attr(not(windows), allow(dead_code))]
fn encoded_relaunch_script() -> String {
    use base64::Engine;
    let utf16: Vec<u8> = RELAUNCH_SCRIPT
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    base64::engine::general_purpose::STANDARD.encode(utf16)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn relaunch_command(
    powershell: &Path,
    relaunch: &Relaunch,
    wait_pid: u32,
    wait_path: &Path,
) -> std::process::Command {
    let mut command = std::process::Command::new(powershell);
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "RemoteSigned",
            "-WindowStyle",
            "Hidden",
            "-EncodedCommand",
        ])
        .arg(encoded_relaunch_script())
        .env(RELAUNCH_START_SCRIPT_VARIABLE, &relaunch.start_script)
        .env(RELAUNCH_MANIFEST_VARIABLE, &relaunch.manifest_path)
        .env(RELAUNCH_WAIT_PID_VARIABLE, wait_pid.to_string())
        .env(RELAUNCH_WAIT_PATH_VARIABLE, wait_path)
        .env_remove(LAUNCH_PROFILE_VARIABLE)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    command
}

#[cfg(windows)]
fn spawn_relaunch(relaunch: &Relaunch) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let system_root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    let powershell = system_root
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let exe = std::env::current_exe()?;
    let mut command = relaunch_command(&powershell, relaunch, std::process::id(), &exe);
    command.creation_flags(CREATE_NO_WINDOW);
    command.spawn().map(|_| ())
}

#[cfg(not(windows))]
fn spawn_relaunch(_relaunch: &Relaunch) -> std::io::Result<()> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn relaunch_in(root: &Path) -> Relaunch {
        Relaunch {
            start_script: root.join("scripts").join(START_SCRIPT_NAME),
            manifest_path: root.join("deployment").join("deployment.json"),
        }
    }

    fn marker_text(relaunch: &Relaunch) -> String {
        json!({
            "schema": MARKER_SCHEMA,
            "start_script": relaunch.start_script,
            "manifest_path": relaunch.manifest_path,
        })
        .to_string()
    }

    #[test]
    fn env_and_marker_matrix() {
        let root = tempfile::tempdir().unwrap();
        let relaunch = relaunch_in(root.path());
        let present = || MarkerState::Present(relaunch.clone());

        // absent/absent: a developer machine, unchanged behaviour.
        assert_eq!(
            decide(VariableState::Absent, MarkerState::Absent),
            LaunchProfile::Developer
        );
        // marker only: safe state with relaunch.
        assert_eq!(
            decide(VariableState::Absent, present()),
            LaunchProfile::SafeState {
                relaunch: Some(relaunch.clone())
            }
        );
        // variable only, and both: normal start.
        assert_eq!(
            decide(VariableState::Deployment, MarkerState::Absent),
            LaunchProfile::Deployment
        );
        assert_eq!(
            decide(VariableState::Deployment, present()),
            LaunchProfile::Deployment
        );
        // Malformed marker: safe state without relaunch.
        assert_eq!(
            decide(VariableState::Absent, MarkerState::Invalid),
            LaunchProfile::SafeState { relaunch: None }
        );
        // Malformed variable value fails closed with or without a marker.
        assert_eq!(
            decide(VariableState::Unexpected, MarkerState::Absent),
            LaunchProfile::SafeState { relaunch: None }
        );
        assert_eq!(
            decide(VariableState::Unexpected, MarkerState::Invalid),
            LaunchProfile::SafeState { relaunch: None }
        );
        assert_eq!(
            decide(VariableState::Unexpected, present()),
            LaunchProfile::SafeState {
                relaunch: Some(relaunch.clone())
            }
        );
        assert!(!LaunchProfile::Developer.is_safe_state());
        assert!(!LaunchProfile::Deployment.is_safe_state());
    }

    #[test]
    fn only_the_exact_variable_value_is_a_deployment_launch() {
        assert_eq!(variable_state(None), VariableState::Absent);
        assert_eq!(
            variable_state(Some(OsString::from("deployment"))),
            VariableState::Deployment
        );
        for value in ["", "Deployment", "deployment ", "1", "developer"] {
            assert_eq!(
                variable_state(Some(OsString::from(value))),
                VariableState::Unexpected,
                "{value:?}"
            );
        }
    }

    #[test]
    fn marker_file_states() {
        let root = tempfile::tempdir().unwrap();
        let relaunch = relaunch_in(root.path());
        let path = marker_path_in(root.path());
        assert!(path.ends_with(Path::new("ScreenWise").join("launch-marker.json")));

        // Missing file (and missing folder) is absent; unresolved location is invalid.
        assert_eq!(read_marker(Some(&path)), MarkerState::Absent);
        assert_eq!(read_marker(None), MarkerState::Invalid);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, marker_text(&relaunch)).unwrap();
        assert_eq!(
            read_marker(Some(&path)),
            MarkerState::Present(relaunch.clone())
        );

        // A byte-order mark (Windows PowerShell UTF-8) is tolerated.
        std::fs::write(&path, format!("\u{feff}{}", marker_text(&relaunch))).unwrap();
        assert_eq!(
            read_marker(Some(&path)),
            MarkerState::Present(relaunch.clone())
        );

        // Malformed content, invalid UTF-8 and oversized files are invalid.
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(read_marker(Some(&path)), MarkerState::Invalid);
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(read_marker(Some(&path)), MarkerState::Invalid);
        std::fs::write(&path, " ".repeat(MARKER_MAX_BYTES as usize + 1)).unwrap();
        assert_eq!(read_marker(Some(&path)), MarkerState::Invalid);

        // A directory in the record's place is unreadable, so invalid.
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert_eq!(read_marker(Some(&path)), MarkerState::Invalid);
    }

    #[test]
    fn malformed_marker_content_is_invalid() {
        let root = tempfile::tempdir().unwrap();
        let relaunch = relaunch_in(root.path());
        assert_eq!(
            parse_marker(&marker_text(&relaunch)),
            MarkerState::Present(relaunch.clone())
        );
        let script = relaunch.start_script.to_string_lossy().into_owned();
        let manifest = relaunch.manifest_path.to_string_lossy().into_owned();
        let other_script = root.path().join("other.ps1").to_string_lossy().into_owned();
        let not_json = root
            .path()
            .join("deployment.txt")
            .to_string_lossy()
            .into_owned();
        let traversal = root
            .path()
            .join("x")
            .join("..")
            .join(START_SCRIPT_NAME)
            .to_string_lossy()
            .into_owned();
        // Network and device paths are refused.
        #[cfg(windows)]
        for unc in [
            r"\\server\share\Start-ScreenWise.ps1",
            r"\\?\C:\x\Start-ScreenWise.ps1",
        ] {
            let text =
                json!({"schema": MARKER_SCHEMA, "start_script": unc, "manifest_path": manifest})
                    .to_string();
            assert_eq!(parse_marker(&text), MarkerState::Invalid, "{unc}");
        }
        let cases = [
            json!({"schema": "other", "start_script": script, "manifest_path": manifest}),
            json!({"start_script": script, "manifest_path": manifest}),
            json!({"schema": MARKER_SCHEMA, "manifest_path": manifest}),
            json!({"schema": MARKER_SCHEMA, "start_script": script}),
            json!({"schema": MARKER_SCHEMA, "start_script": script, "manifest_path": manifest, "extra": 1}),
            json!({"schema": MARKER_SCHEMA, "start_script": "Start-ScreenWise.ps1", "manifest_path": manifest}),
            json!({"schema": MARKER_SCHEMA, "start_script": script, "manifest_path": "deployment.json"}),
            json!({"schema": MARKER_SCHEMA, "start_script": other_script, "manifest_path": manifest}),
            json!({"schema": MARKER_SCHEMA, "start_script": script, "manifest_path": not_json}),
            json!({"schema": MARKER_SCHEMA, "start_script": traversal, "manifest_path": manifest}),
            json!({"schema": MARKER_SCHEMA, "start_script": format!("{script}\u{0}"), "manifest_path": manifest}),
            json!({"schema": MARKER_SCHEMA, "start_script": 1, "manifest_path": manifest}),
            json!([]),
            json!(null),
        ];
        for case in cases {
            assert_eq!(
                parse_marker(&case.to_string()),
                MarkerState::Invalid,
                "{case}"
            );
        }
        assert_eq!(parse_marker(""), MarkerState::Invalid);
    }

    #[test]
    fn safe_state_refuses_recording_server_and_pi_starts() {
        let root = tempfile::tempdir().unwrap();
        assert!(start_gate(&LaunchProfile::Developer).is_ok());
        assert!(start_gate(&LaunchProfile::Deployment).is_ok());
        for profile in [
            LaunchProfile::SafeState { relaunch: None },
            LaunchProfile::SafeState {
                relaunch: Some(relaunch_in(root.path())),
            },
        ] {
            assert_eq!(start_gate(&profile), Err(SAFE_STATE_NOTICE.to_string()));
        }
    }

    /// Every start path the safe state relies on keeps calling the gate, and
    /// setup leaves for the safe state before the backend thread is started.
    #[test]
    fn the_deploy_scripts_marker_parses() {
        // The schema the PowerShell writer uses is this one.
        let module = include_str!("../../../../scripts/windows/deployment/Deployment.psm1");
        assert!(module.contains(&format!("'{MARKER_SCHEMA}'")));
        // `[ordered]@{...} | ConvertTo-Json -Compress` output, as written
        // (UTF-8 without a byte-order mark).
        #[cfg(windows)]
        {
            let text = r#"{"schema":"screenwise.launch-marker.v1","start_script":"D:\\Repo Dir\\scripts\\windows\\deployment\\Start-ScreenWise.ps1","manifest_path":"D:\\Repo Dir\\.local\\deployment\\deployment.json"}"#;
            assert_eq!(
                parse_marker(text),
                MarkerState::Present(Relaunch {
                    start_script: PathBuf::from(
                        r"D:\Repo Dir\scripts\windows\deployment\Start-ScreenWise.ps1"
                    ),
                    manifest_path: PathBuf::from(r"D:\Repo Dir\.local\deployment\deployment.json"),
                })
            );
        }
    }

    #[test]
    fn start_paths_call_the_gate() {
        const GATE: &str = "crate::launch_profile::require_normal_start()";
        for (name, source) in [
            ("server_core.rs", include_str!("server_core.rs")),
            ("capture_session.rs", include_str!("capture_session.rs")),
            ("pi.rs", include_str!("pi.rs")),
        ] {
            assert!(source.contains(GATE), "{name} must call the launch gate");
        }
        let main = include_str!("main.rs");
        let safe_state = main
            .find("crate::launch_profile::enter_safe_state(")
            .expect("setup enters the safe state");
        for later in [
            "register_all()",
            "get_base_dir(app_handle, None)",
            "store::init_store(",
            "server_core::ServerCore::start(",
            "autostart_manager.enable()",
            "retention::auto_start(",
        ] {
            let position = main.find(later).expect(later);
            assert!(
                safe_state < position,
                "safe state must return before {later}"
            );
        }
    }

    #[test]
    fn relaunch_passes_recorded_values_only_as_environment() {
        let root = tempfile::tempdir().unwrap();
        let relaunch = relaunch_in(root.path());
        let powershell = root.path().join("powershell.exe");
        let exe = root.path().join("screenpipe-app.exe");
        let command = relaunch_command(&powershell, &relaunch, 4242, &exe);
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[args.len() - 2], "-EncodedCommand");
        assert_eq!(args.last().unwrap(), &encoded_relaunch_script());
        assert!(!args
            .iter()
            .any(|arg| arg.contains(&*relaunch.start_script.to_string_lossy())));
        let envs: Vec<_> = command.get_envs().collect();
        let value = |name: &str| {
            envs.iter()
                .find(|(key, _)| *key == std::ffi::OsStr::new(name))
                .map(|(_, value)| value.map(|v| v.to_os_string()))
        };
        assert_eq!(
            value(RELAUNCH_START_SCRIPT_VARIABLE),
            Some(Some(relaunch.start_script.clone().into_os_string()))
        );
        assert_eq!(
            value(RELAUNCH_MANIFEST_VARIABLE),
            Some(Some(relaunch.manifest_path.clone().into_os_string()))
        );
        assert_eq!(
            value(RELAUNCH_WAIT_PID_VARIABLE),
            Some(Some(OsString::from("4242")))
        );
        assert_eq!(
            value(RELAUNCH_WAIT_PATH_VARIABLE),
            Some(Some(exe.clone().into_os_string()))
        );
        assert!(args
            .windows(2)
            .any(|pair| pair == ["-ExecutionPolicy", "RemoteSigned"]));
        assert!(!RELAUNCH_SCRIPT.contains("Exception.Message"));
        // The relaunched launcher sets the profile itself; never inherit one.
        assert_eq!(value(LAUNCH_PROFILE_VARIABLE), Some(None));
        for name in [
            RELAUNCH_START_SCRIPT_VARIABLE,
            RELAUNCH_MANIFEST_VARIABLE,
            RELAUNCH_WAIT_PID_VARIABLE,
            RELAUNCH_WAIT_PATH_VARIABLE,
        ] {
            assert!(RELAUNCH_SCRIPT.contains(name), "{name}");
        }
        assert!(RELAUNCH_SCRIPT.contains("-ManifestPath $manifestPath"));
    }
}
