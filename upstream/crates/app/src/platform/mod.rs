#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{ask, browse, open, prepare_console};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{
    ask, autostart_enabled, browse, open, prepare_console, random, reset_cursor, set_autostart, set_cursor,
    sha256, system_folder,
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{ask, browse, open, prepare_console};

#[cfg(unix)]
pub fn random(secret: &mut [u8]) -> std::io::Result<()> {
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom")?, secret)
}
