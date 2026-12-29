use pitterpat_core::cursor::Cursor;
use std::io;

pub const SUPPORTED: bool = cfg!(any(target_os = "linux", windows));

#[cfg(windows)]
pub fn put_on(cursor: Cursor) -> io::Result<()> {
    crate::platform::set_cursor(cursor)
}

#[cfg(windows)]
pub fn take_off() -> io::Result<()> {
    crate::platform::reset_cursor()
}

#[cfg(windows)]
pub fn forget() -> io::Result<()> {
    take_off()
}

#[cfg(target_os = "macos")]
pub fn put_on(_: Cursor) -> io::Result<()> {
    Err(io::Error::other("macOS does not let apps change the cursor"))
}

#[cfg(target_os = "macos")]
pub fn take_off() -> io::Result<()> {
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn forget() -> io::Result<()> {
    Ok(())
}

#[cfg(target_os = "linux")]
pub use theme::{forget, put_on, take_off};

#[cfg(target_os = "linux")]
mod theme {
    use super::*;
    use crate::settings::folder;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    const PREFIX: &str = "Pitterpat";
    const SIDES: [usize; 6] = [24, 32, 40, 48, 64, 96];
    const NAMES: [&str; 4] = ["default", "left_ptr", "arrow", "top_left_arrow"];

    fn variable(name: &str) -> Option<String> {
        std::env::var(name).ok().filter(|v| !v.is_empty())
    }

    fn home() -> PathBuf {
        variable("HOME").map(PathBuf::from).unwrap_or_default()
    }

    fn icons() -> PathBuf {
        home().join(".local/share/icons")
    }

    fn login_file() -> PathBuf {
        folder().with_file_name("environment.d").join("95-pitterpat-cursor.conf")
    }

    fn before_file() -> PathBuf {
        folder().join("cursor.before")
    }

    fn desktop() -> String {
        variable("XDG_CURRENT_DESKTOP").unwrap_or_default().to_ascii_lowercase()
    }

    fn ask(words: &[&str]) -> Option<String> {
        let out = Command::new(words[0]).args(&words[1..]).stderr(Stdio::null()).output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
        (out.status.success() && !text.is_empty()).then_some(text)
    }

    fn tell(words: &[&str]) -> bool {
        Command::new(words[0])
            .args(&words[1..])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    const GNOME: [&str; 2] = ["org.gnome.desktop.interface", "cursor-theme"];
    const CINNAMON: [&str; 2] = ["org.cinnamon.desktop.interface", "cursor-theme"];
    const MATE: [&str; 2] = ["org.mate.peripherals-mouse", "cursor-theme"];

    fn schema(desktop: &str) -> [&'static str; 2] {
        match desktop {
            d if d.contains("cinnamon") => CINNAMON,
            d if d.contains("mate") => MATE,
            _ => GNOME,
        }
    }

    fn current() -> String {
        let desktop = desktop();
        let asked = if desktop.contains("kde") {
            ask(&["kreadconfig6", "--file", "kcminputrc", "--group", "Mouse", "--key", "cursorTheme"])
        } else if desktop.contains("xfce") {
            ask(&["xfconf-query", "-c", "xsettings", "-p", "/Gtk/CursorThemeName"])
        } else {
            let [schema, key] = schema(&desktop);
            ask(&["gsettings", "get", schema, key])
        };
        asked
            .or_else(|| variable("XCURSOR_THEME"))
            .filter(|n| !n.starts_with(PREFIX))
            .unwrap_or_else(|| "default".into())
    }

    fn choose(name: &str) -> bool {
        let desktop = desktop();
        let size = variable("XCURSOR_SIZE").unwrap_or_else(|| "24".into());
        if desktop.contains("kde") {
            return tell(&["plasma-apply-cursortheme", name]);
        }
        if desktop.contains("xfce") {
            return tell(&["xfconf-query", "-c", "xsettings", "-p", "/Gtk/CursorThemeName", "-s", name]);
        }
        let [schema, key] = schema(&desktop);
        let told = tell(&["gsettings", "set", schema, key, name]);
        if desktop.contains("hyprland") {
            return tell(&["hyprctl", "setcursor", name, &size]);
        }
        if desktop.contains("sway") {
            return tell(&["swaymsg", "seat", "*", "xcursor_theme", name, &size]);
        }
        told
    }

    pub fn put_on(cursor: Cursor) -> io::Result<()> {
        let before = std::fs::read_to_string(before_file()).unwrap_or_else(|_| current());
        std::fs::create_dir_all(folder())?;
        std::fs::write(before_file(), &before)?;
        let name = format!("{PREFIX}-{}", cursor.code().replace('.', "-"));
        write_theme(&icons(), &name, cursor, &before)?;
        if desktop().contains("cosmic") {
            let file = login_file();
            let line = format!("XCURSOR_THEME={name}\n");
            if std::fs::read_to_string(&file).ok().as_ref() != Some(&line) {
                std::fs::create_dir_all(file.parent().unwrap_or(Path::new(".")))?;
                std::fs::write(file, line)?;
                eprintln!("pitterpat: COSMIC reads its cursor when you log in, so log out and in to see it");
            }
        }
        if choose(&name) { Ok(()) } else { Err(io::Error::other("this desktop did not accept a new cursor")) }
    }

    pub fn take_off() -> io::Result<()> {
        let Ok(before) = std::fs::read_to_string(before_file()) else {
            return Ok(());
        };
        if !choose(before.trim()) {
            return Err(io::Error::other(format!("could not go back to the {before} cursor")));
        }
        std::fs::remove_file(before_file())
    }

    pub fn forget() -> io::Result<()> {
        take_off()?;
        let _ = std::fs::remove_file(login_file());
        for entry in std::fs::read_dir(icons()).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with(&format!("{PREFIX}-")) {
                std::fs::remove_dir_all(entry.path())?;
            }
        }
        Ok(())
    }

    fn write_theme(icons: &Path, name: &str, cursor: Cursor, before: &str) -> io::Result<()> {
        let folder = icons.join(name).join("cursors");
        std::fs::create_dir_all(&folder)?;
        let index = format!("[Icon Theme]\nName={name}\nInherits={}\n", before.trim());
        std::fs::write(icons.join(name).join("index.theme"), index)?;
        let data = encode(cursor);
        NAMES.iter().try_for_each(|n| std::fs::write(folder.join(n), &data))
    }

    fn encode(cursor: Cursor) -> Vec<u8> {
        const IMAGE: u32 = 0xFFFD_0002;
        let mut out = b"Xcur".to_vec();
        let put = |out: &mut Vec<u8>, words: &[u32]| {
            out.extend(words.iter().flat_map(|w| w.to_le_bytes()));
        };
        put(&mut out, &[16, 0x1_0000, SIDES.len() as u32]);
        let mut at = 16 + 12 * SIDES.len();
        for side in SIDES {
            put(&mut out, &[IMAGE, side as u32, at as u32]);
            at += 36 + side * side * 4;
        }
        for side in SIDES {
            let art = cursor.art(side);
            let n = side as u32;
            put(&mut out, &[36, IMAGE, n, 1, n, n, art.hot.0 as u32, art.hot.1 as u32, 0]);
            for p in art.pixels {
                let [r, g, b, a] = p.to_le_bytes();
                out.extend([b, g, r, a]);
            }
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_size_is_where_the_table_says_it_is() {
            let data = encode(Cursor::parse("dot.sky").unwrap());
            let word = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
            for (i, side) in SIDES.into_iter().enumerate() {
                let at = word(16 + i * 12 + 8) as usize;
                assert_eq!([word(at), word(at + 8), word(at + 16)], [36, side as u32, side as u32]);
            }
            let last = SIDES[SIDES.len() - 1];
            assert_eq!(data.len(), word(16 + (SIDES.len() - 1) * 12 + 8) as usize + 36 + last * last * 4);
        }
    }
}
