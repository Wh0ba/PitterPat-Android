use pitterpat_core::cursor::Cursor;
use pitterpat_core::link::{Version, pairs};
use pitterpat_core::look::Look;
use pitterpat_core::pet::INSTANT;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Look,
    pub cursor: Option<Cursor>,
    pub speed: f32,
    pub nap_after: f32,
    pub max_fps: f32,
    pub sound: bool,
    pub paused: bool,
    pub updates: bool,
    pub obs: bool,
    pub asked_to_start: bool,
    pub offered: Version,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            look: Look::default(),
            cursor: None,
            speed: 1.0,
            nap_after: 25.0,
            max_fps: 60.0,
            sound: false,
            paused: false,
            updates: true,
            obs: false,
            asked_to_start: false,
            offered: Version::default(),
        }
    }
}

pub fn folder() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = || var("HOME").unwrap_or_else(|| PathBuf::from("."));
    let base = if cfg!(windows) {
        var("APPDATA").unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        var("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config"))
    };
    base.join("pitterpat")
}

fn file() -> PathBuf {
    folder().join("settings.conf")
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(file()).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(folder())?;
        let draft = folder().join(format!("settings.{}.tmp", std::process::id()));
        std::fs::write(&draft, self.render())?;
        std::fs::rename(draft, file())
    }

    pub fn changed_at() -> Option<SystemTime> {
        std::fs::metadata(file()).and_then(|m| m.modified()).ok()
    }

    pub fn parse(text: &str) -> Settings {
        Settings::default().with(text)
    }

    pub fn with(&self, text: &str) -> Settings {
        let mut s = self.clone();
        for (key, value) in pairs(text) {
            let number = |lo: f32, hi: f32, old: f32| {
                value.parse::<f32>().ok().filter(|v| v.is_finite()).map_or(old, |v| v.clamp(lo, hi))
            };
            let switch = matches!(value, "true" | "yes" | "on" | "1");
            match key {
                "look" => s.look = Look::parse(value).unwrap_or(s.look),
                "cursor" => {
                    s.cursor = if value == "off" { None } else { Cursor::parse(value).ok().or(s.cursor) }
                }
                "speed" => s.speed = number(0.3, INSTANT, s.speed),
                "nap_after" => s.nap_after = number(3.0, 3600.0, s.nap_after),
                "max_fps" => s.max_fps = number(10.0, 240.0, s.max_fps),
                "sound" => s.sound = switch,
                "paused" => s.paused = switch,
                "updates" => s.updates = switch,
                "obs" => s.obs = switch,
                "asked_to_start" => s.asked_to_start = switch,
                "offered" => s.offered = Version::parse(value).unwrap_or_default(),
                _ => {}
            }
        }
        s
    }

    pub fn render(&self) -> String {
        format!(
            "# Pitterpat reloads this file as soon as it changes.\n\
             look = {}\n\
             cursor = {}\n\
             speed = {}\n\
             nap_after = {}\n\
             max_fps = {}\n\
             sound = {}\n\
             paused = {}\n\
             updates = {}\n\
             obs = {}\n\
             asked_to_start = {}\n\
             offered = {}\n",
            self.look.code(),
            self.cursor.map_or("off".into(), |c| c.code()),
            self.speed,
            self.nap_after,
            self.max_fps,
            self.sound,
            self.paused,
            self.updates,
            self.obs,
            self.asked_to_start,
            self.offered
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::link::PACES;

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            look: Look::parse("axolotl.wild.crown.140").unwrap(),
            cursor: Cursor::parse("dot.grape").ok(),
            speed: 0.5,
            nap_after: 90.0,
            max_fps: 30.0,
            sound: true,
            paused: true,
            updates: false,
            obs: true,
            asked_to_start: true,
            offered: Version([1, 20, 3]),
        };
        assert_eq!(Settings::parse(&s.render()), s);
    }

    #[test]
    fn broken_lines_fall_back_to_defaults() {
        let s = Settings::parse("look = unicorn\nspeed = NaN\n???\nmax_fps = 9999\n");
        assert_eq!(s.look, Look::default());
        assert_eq!(s.speed, 1.0);
        assert_eq!(s.max_fps, 240.0);
    }

    #[test]
    fn a_change_leaves_everything_else_alone() {
        let before = Settings {
            look: Look::parse("fox.arctic.scarf.80").unwrap(),
            cursor: Cursor::parse("dot.grape").ok(),
            sound: true,
            ..Settings::default()
        };
        let after = before.with("speed = 1.5");
        assert_eq!(after, Settings { speed: 1.5, ..before.clone() });
        assert_eq!(before.with("look = unicorn.blue&cursor = laser&magic = on"), before);
        assert_eq!(before.with("cursor = off").cursor, None);
    }

    #[test]
    fn every_follow_speed_on_offer_is_kept_and_none_goes_past_instant() {
        for (name, speed) in PACES {
            assert_eq!(Settings::parse(&format!("speed = {speed}")).speed, speed, "{name}");
        }
        assert_eq!(Settings::parse("speed = 50").speed, INSTANT);
    }
}
