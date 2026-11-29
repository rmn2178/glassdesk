pub mod accessories;
pub mod appbar;
pub mod autostart;
pub mod control_center;
pub mod dock_link;
pub mod end_task;
pub mod files;
pub mod folder;
pub mod icon_cache;
pub mod icons;
pub mod imagery;
pub mod jumplist;
pub mod keyboard;
pub mod launcher;
pub mod log;
pub mod monitor;
pub mod names;
pub mod pins;
pub mod power;
pub mod recycle_bin;
pub mod screen;
pub mod spotlight;
pub mod status;
pub mod system;
pub mod taskband;
pub mod taskbar;
pub mod tracker;
pub mod updates;
pub mod watch;
pub mod window_actions;

use std::path::PathBuf;

fn system_root() -> PathBuf {
    std::env::var_os("SystemRoot")
        .or_else(|| std::env::var_os("WINDIR"))
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
}

/// Resolves an executable inside `%SystemRoot%` (for example `explorer.exe`).
#[must_use]
pub fn windows_exe(name: &str) -> PathBuf {
    system_root().join(name)
}

/// Resolves an executable inside `%SystemRoot%\System32` (for example
/// `powercfg.exe` or `WindowsPowerShell\v1.0\powershell.exe`).
#[must_use]
pub fn system32_exe(name: &str) -> PathBuf {
    system_root().join("System32").join(name)
}
