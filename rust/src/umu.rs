//! Build a launch command for a manually added Windows game through UMU.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::Command;

pub enum PrefixTool<'a> {
    Winetricks,
    Winecfg,
    Program(&'a Path),
}

/// Construct `umu-run <executable> <args...>` with the selected Proton and
/// prefix configured in the child process environment.
///
/// `proton_path` may be empty to omit `PROTONPATH` and let UMU Launcher choose
/// its default Proton build, UMU's `GE-Proton` alias, or an existing directory
/// containing a Proton build. `wineprefix` may be created by UMU; `executable`
/// must be an existing file. `cwd`, when supplied, must be an existing directory.
pub fn build_command(
    proton_path: &Path,
    wineprefix: &Path,
    gameid: &str,
    store: &str,
    executable: &Path,
    args: &[OsString],
    cwd: Option<&Path>,
    mangohud: bool,
    gamemode: bool,
    wayland_driver: bool,
) -> io::Result<Command> {
    if !proton_path.as_os_str().is_empty() {
        validate_path_value(proton_path, "Proton path")?;
    }
    if !proton_path.as_os_str().is_empty() && proton_path != Path::new("GE-Proton") {
        require_dir(proton_path, "Proton path")?;
        require_file(&proton_path.join("proton"), "Proton executable")?;
    }
    validate_path_value(wineprefix, "WINEPREFIX")?;
    require_file(executable, "game executable")?;
    if let Some(path) = cwd {
        require_dir(path, "working directory")?;
    }
    validate_value(gameid, "GAMEID")?;
    validate_value(store, "STORE")?;

    let umu_run = resolve_umu_run()?;
    let mut command = if mangohud {
        let mut command = Command::new("mangohud");
        if gamemode {
            command.arg("gamemoderun");
        }
        command.arg(&umu_run);
        command
    } else if gamemode {
        let mut command = Command::new("gamemoderun");
        command.arg(&umu_run);
        command
    } else {
        Command::new(&umu_run)
    };
    command
        .arg(executable)
        .args(args)
        .env("WINEPREFIX", wineprefix)
        .env("GAMEID", gameid)
        .env("STORE", store);
    if wayland_driver {
        command.env("PROTON_ENABLE_WAYLAND", "1");
    } else {
        command.env_remove("PROTON_ENABLE_WAYLAND");
    }
    if !proton_path.as_os_str().is_empty() {
        command.env("PROTONPATH", proton_path);
    }
    if let Some(path) = cwd {
        command.current_dir(path);
    }
    Ok(command)
}

pub fn build_prefix_tool_command(
    proton_path: &Path,
    wineprefix: &Path,
    gameid: &str,
    store: &str,
    wayland_driver: bool,
    tool: PrefixTool<'_>,
) -> io::Result<Command> {
    if !proton_path.as_os_str().is_empty() {
        validate_path_value(proton_path, "Proton path")?;
    }
    if !proton_path.as_os_str().is_empty() && proton_path != Path::new("GE-Proton") {
        require_dir(proton_path, "Proton path")?;
        require_file(&proton_path.join("proton"), "Proton executable")?;
    }
    validate_path_value(wineprefix, "WINEPREFIX")?;
    validate_value(gameid, "GAMEID")?;
    validate_value(store, "STORE")?;

    let mut command = Command::new(resolve_umu_run()?);
    let (gameid, store) = match tool {
        PrefixTool::Winetricks => {
            command.arg("");
            ("winetricks-gui", "none")
        }
        PrefixTool::Winecfg => {
            command.arg("winecfg");
            (gameid, store)
        }
        PrefixTool::Program(path) => {
            require_file(path, "program executable")?;
            if path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_none_or(|extension| !extension.eq_ignore_ascii_case("exe"))
            {
                return Err(input_error("program must be a .exe file".into()));
            }
            command.arg(path);
            (gameid, store)
        }
    };
    command
        .env("WINEPREFIX", wineprefix)
        .env("GAMEID", gameid)
        .env("STORE", store);
    if wayland_driver {
        command.env("PROTON_ENABLE_WAYLAND", "1");
    } else {
        command.env_remove("PROTON_ENABLE_WAYLAND");
    }
    if !proton_path.as_os_str().is_empty() {
        command.env("PROTONPATH", proton_path);
    }
    Ok(command)
}

fn resolve_umu_run() -> io::Result<std::path::PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&paths) {
            let candidate = directory.join("umu-run");
            if is_executable_file(&candidate) {
                return Ok(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let candidate = Path::new(&home).join(".local/bin/umu-run");
        if is_executable_file(&candidate) {
            return Ok(candidate);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "umu-run was not found on PATH or in ~/.local/bin",
    ))
}

fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        return std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn require_dir(path: &Path, label: &str) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(input_error(format!("{label} is required")));
    }
    if !path.is_dir() {
        return Err(input_error(format!(
            "{label} is not an existing directory: {}",
            path.display()
        )));
    }
    Ok(())
}

fn require_file(path: &Path, label: &str) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(input_error(format!("{label} is required")));
    }
    if !path.is_file() {
        return Err(input_error(format!(
            "{label} is not an existing file: {}",
            path.display()
        )));
    }
    Ok(())
}

fn validate_path_value(path: &Path, label: &str) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(input_error(format!("{label} is required")));
    }
    if path.to_string_lossy().contains('\0') {
        return Err(input_error(format!("{label} contains a NUL byte")));
    }
    Ok(())
}

fn validate_value(value: &str, label: &str) -> io::Result<()> {
    if value.trim().is_empty() {
        return Err(input_error(format!("{label} is required")));
    }
    if value.contains('\0') {
        return Err(input_error(format!("{label} contains a NUL byte")));
    }
    Ok(())
}

fn input_error(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
