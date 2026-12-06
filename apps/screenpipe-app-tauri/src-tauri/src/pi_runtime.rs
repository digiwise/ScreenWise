//! Package location is independent of mutable per-recording Pi state.
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

pub fn install_directory(data: &Path, explicit: Option<&OsStr>) -> Result<PathBuf, String> {
    let path = explicit
        .map(PathBuf::from)
        .unwrap_or_else(|| data.join("pi-agent"));
    if !path.is_absolute()
        || path.file_name() != Some(OsStr::new("pi-agent"))
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err("Pi runtime must be an absolute pi-agent directory without parent traversal; no fallback was selected.".into());
    }
    reject_links(&path)?;
    Ok(path)
}

pub fn reject_links(path: &Path) -> Result<(), String> {
    for ancestor in path.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(metadata) => {
                #[cfg(windows)]
                let linked = {
                    use std::os::windows::fs::MetadataExt;
                    metadata.file_attributes() & 0x400 != 0
                };
                #[cfg(not(windows))]
                let linked = metadata.file_type().is_symlink();
                if linked {
                    return Err(
                        "Pi runtime path contains a filesystem link; no runtime was started."
                            .into(),
                    );
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {
                return Err(
                    "Pi runtime path could not be inspected; no runtime was started.".into(),
                )
            }
        }
    }
    Ok(())
}

pub fn config_directory(data: &Path) -> PathBuf {
    data.join("pi-agent-config")
}

pub fn recording_api_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

pub fn tools_disabled(value: Option<&str>) -> Result<bool, String> {
    match value {
        None | Some("0") => Ok(false),
        Some("1") => Ok(true),
        _ => Err("Invalid ScreenWise Pi tool mode; no agent was started.".into()),
    }
}

/// Which tools a Pi agent gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PiToolMode {
    /// Synthetic validation: no tools at all.
    NoTools,
    /// The compiled default: only the owned read-only recording extension.
    RecordingOnly,
    /// Pi's built-in tools; only with `SCREENWISE_PI_FULL_TOOLS=1`.
    Full,
}

/// The single Pi tool-mode decision. `tool_free` is the validation/no-tools
/// request; `full_tools` is `SCREENWISE_PI_FULL_TOOLS`; `recording_only` is
/// the older `SCREENWISE_PI_RECORDING_TOOLS_ONLY`, still accepted but no
/// longer needed (it can only restrict). Each flag is strictly `0` or `1`;
/// conflicting requests start no agent.
pub fn tool_mode(
    tool_free: bool,
    full_tools: Option<&str>,
    recording_only: Option<&str>,
) -> Result<PiToolMode, String> {
    let full = tools_disabled(full_tools)?;
    let recording_only = tools_disabled(recording_only)?;
    if (full && (tool_free || recording_only)) || (tool_free && recording_only) {
        return Err("Conflicting ScreenWise Pi tool modes; no agent was started.".into());
    }
    Ok(if tool_free {
        PiToolMode::NoTools
    } else if full {
        PiToolMode::Full
    } else {
        PiToolMode::RecordingOnly
    })
}

pub fn recording_extension() -> Result<PathBuf, String> {
    let executable = std::env::current_exe()
        .map_err(|_| "Cannot locate the owned Pi recording extension.".to_string())?;
    let directory = executable
        .parent()
        .ok_or("Cannot locate the owned Pi recording extension.")?
        .join("assets")
        .join("pi");
    verify_recording_extension(&directory)
}

fn verify_recording_extension(directory: &Path) -> Result<PathBuf, String> {
    let extension = directory.join("recording-api.ts");
    for (path, expected) in [
        (
            &extension,
            include_str!("../../../../scripts/windows/deployment/pi/recording-api.ts"),
        ),
        (
            &directory.join("recording-api-core.mjs"),
            include_str!("../../../../scripts/windows/deployment/pi/recording-api-core.mjs"),
        ),
    ] {
        reject_links(path)?;
        let actual = std::fs::read_to_string(path).map_err(|_| {
            "Owned Pi recording extension is missing; redeploy ScreenWise.".to_string()
        })?;
        if actual != expected {
            return Err(
                "Owned Pi recording extension changed; no agent was started. Redeploy ScreenWise."
                    .into(),
            );
        }
    }
    Ok(extension)
}

pub fn configure_recording_tools(
    cmd: &mut std::process::Command,
    bun: &str,
    extension: &Path,
) -> Result<(), String> {
    let directory = Path::new(bun)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("Pi recording retrieval requires an explicit Bun executable.")?;
    if !extension.is_absolute() {
        return Err("Pi recording extension must have an absolute path.".into());
    }
    // Keep prompt experiments independent of Rust builds; embed the settled text.
    let prompt = format!(
        "{}\nCurrent local date/time: {}. Resolve relative dates using this local offset unless the user specifies another timezone.",
        include_str!("../../../../scripts/windows/deployment/pi/recording-prompt.txt"),
        chrono::Local::now().to_rfc3339()
    );
    cmd.env("PATH", directory)
        .env_remove("BASH_ENV")
        .args([
            "--no-builtin-tools",
            "--tools",
            "screenwise_recordings",
            "--no-extensions",
            "--no-skills",
            "--no-prompt-templates",
            "--no-themes",
            "--no-context-files",
        ])
        .args(["--system-prompt", &prompt, "--extension"])
        .arg(extension);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        std::env::temp_dir().join(format!("screenwise-pi-path-tests-{}", std::process::id()))
    }

    #[test]
    fn shared_runtime_does_not_select_the_recording_directory() {
        let shared = root().join("runtimes/0.75.4/pi-agent");
        let a = root().join("recording-a");
        let b = root().join("recording-b");
        assert_eq!(
            install_directory(&a, Some(shared.as_os_str())).unwrap(),
            shared
        );
        assert_eq!(
            install_directory(&b, Some(shared.as_os_str())).unwrap(),
            shared
        );
        assert_ne!(config_directory(&a), config_directory(&b));
        assert_ne!(config_directory(&a), shared);
    }

    #[test]
    fn absent_override_keeps_the_existing_local_install_contract() {
        let data = root().join("recording");
        assert_eq!(
            install_directory(&data, None).unwrap(),
            data.join("pi-agent")
        );
    }

    #[test]
    fn invalid_override_never_falls_back_to_a_local_package() {
        let data = root();
        for value in [
            OsStr::new(""),
            OsStr::new("pi-agent"),
            OsStr::new("../pi-agent"),
        ] {
            assert!(install_directory(&data, Some(value)).is_err());
        }
        assert!(install_directory(&data, Some(data.as_os_str())).is_err());
        let traversal = data.join("other/../pi-agent");
        assert!(install_directory(&data, Some(traversal.as_os_str())).is_err());
    }

    #[test]
    fn production_tool_mode_is_explicit_and_fail_closed() {
        assert_eq!(tools_disabled(None), Ok(false));
        assert_eq!(tools_disabled(Some("0")), Ok(false));
        assert_eq!(tools_disabled(Some("1")), Ok(true));
        assert!(tools_disabled(Some("")).is_err());
        assert!(tools_disabled(Some("yes")).is_err());
    }

    #[test]
    fn recording_only_is_the_default_tool_mode() {
        assert_eq!(tool_mode(false, None, None), Ok(PiToolMode::RecordingOnly));
        assert_eq!(
            tool_mode(false, Some("0"), None),
            Ok(PiToolMode::RecordingOnly)
        );
        // The older variable stays accepted and can only restrict.
        assert_eq!(
            tool_mode(false, None, Some("1")),
            Ok(PiToolMode::RecordingOnly)
        );
        assert_eq!(
            tool_mode(false, None, Some("0")),
            Ok(PiToolMode::RecordingOnly)
        );
        assert_eq!(tool_mode(true, None, None), Ok(PiToolMode::NoTools));
        assert_eq!(
            tool_mode(true, Some("0"), Some("0")),
            Ok(PiToolMode::NoTools)
        );
    }

    #[test]
    fn full_tools_need_the_explicit_opt_in() {
        assert_eq!(tool_mode(false, Some("1"), None), Ok(PiToolMode::Full));
        assert_eq!(tool_mode(false, Some("1"), Some("0")), Ok(PiToolMode::Full));
        for value in ["", "true", "yes", "2", " 1"] {
            assert!(tool_mode(false, Some(value), None).is_err(), "{value:?}");
            assert!(tool_mode(false, None, Some(value)).is_err(), "{value:?}");
        }
        // Conflicting requests start no agent.
        assert!(tool_mode(false, Some("1"), Some("1")).is_err());
        assert!(tool_mode(true, Some("1"), None).is_err());
        assert!(tool_mode(true, None, Some("1")).is_err());
    }

    #[test]
    fn recording_api_uses_literal_loopback() {
        assert_eq!(recording_api_url(31579), "http://127.0.0.1:31579");
    }

    #[test]
    fn recording_mode_has_only_the_owned_read_only_tool() {
        let mut command = std::process::Command::new("never-execute");
        let extension = root().join("assets/pi/recording-api.ts");
        configure_recording_tools(
            &mut command,
            root().join("bun.exe").to_str().unwrap(),
            &extension,
        )
        .unwrap();
        let args: Vec<_> = command.get_args().map(|v| v.to_string_lossy()).collect();
        assert!(args.contains(&"--no-builtin-tools".into()));
        assert!(args
            .windows(2)
            .any(|w| w == ["--tools", "screenwise_recordings"]));
        assert!(args.contains(&"--no-extensions".into()));
        assert!(args.contains(&"--no-context-files".into()));
        assert!(!args.contains(&"--no-tools".into()));
        assert!(!args.contains(&"bash".into()));
        assert!(configure_recording_tools(&mut command, "NOT FOUND", &extension).is_err());
    }

    #[test]
    fn recording_extension_requires_both_exact_owned_sources() {
        let directory = root().join("extension-integrity");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("recording-api.ts"),
            include_str!("../../../../scripts/windows/deployment/pi/recording-api.ts"),
        )
        .unwrap();
        std::fs::write(
            directory.join("recording-api-core.mjs"),
            include_str!("../../../../scripts/windows/deployment/pi/recording-api-core.mjs"),
        )
        .unwrap();
        assert!(verify_recording_extension(&directory).is_ok());
        std::fs::write(
            directory.join("recording-api-core.mjs"),
            "changed synthetic extension",
        )
        .unwrap();
        assert!(verify_recording_extension(&directory).is_err());
    }
}
