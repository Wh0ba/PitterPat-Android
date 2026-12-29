use std::io;

#[cfg(target_os = "linux")]
mod place {
    use std::path::PathBuf;

    pub fn file() -> PathBuf {
        let config = crate::settings::folder();
        config.with_file_name("autostart").join("pitterpat.desktop")
    }

    pub fn body(exe: &str) -> String {
        let quoted = exe.replace('\\', "\\\\\\\\").replace('"', "\\\\\"").replace('%', "%%");
        format!(
            "[Desktop Entry]\nType=Application\nName=Pitterpat\nComment=A tiny animal that follows your cursor\nExec=\"{quoted}\"\nTerminal=false\n"
        )
    }
}

#[cfg(target_os = "macos")]
mod place {
    use std::path::PathBuf;

    pub fn file() -> PathBuf {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        home.join("Library/LaunchAgents/io.github.rephlexzero.pitterpat.plist")
    }

    pub fn body(exe: &str) -> String {
        let safe = exe.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>io.github.rephlexzero.pitterpat</string>\n<key>ProgramArguments</key><array><string>{safe}</string></array>\n<key>RunAtLoad</key><true/>\n</dict></plist>\n"
        )
    }
}

#[cfg(not(windows))]
pub fn enabled() -> bool {
    place::file().exists()
}

#[cfg(not(windows))]
pub fn set(on: bool) -> io::Result<()> {
    let file = place::file();
    if on {
        let exe = std::env::current_exe()?;
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, place::body(&exe.to_string_lossy()))
    } else if file.exists() {
        std::fs::remove_file(file)
    } else {
        Ok(())
    }
}

#[cfg(windows)]
pub fn enabled() -> bool {
    crate::platform::autostart_enabled()
}

#[cfg(windows)]
pub fn set(on: bool) -> io::Result<()> {
    crate::platform::set_autostart(on)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn desktop_entries_quote_awkward_paths() {
        let body = super::place::body("/opt/my apps/100%/pitterpat");
        assert!(body.contains("Exec=\"/opt/my apps/100%%/pitterpat\"\n"));
    }
}
