use std::io::{Error, Result};
use std::path::{Path, PathBuf};

pub const PACK: &str = "pitterpat-windows-x64.zip";
pub const SUMS: &str = "SHA256SUMS";
const PROGRAM: &str = "pitterpat.exe";
const ICON: &str = "pitterpat.ico";
const BEFORE: &str = "pitterpat.old.exe";

pub struct Upgrade {
    home: PathBuf,
    fresh: PathBuf,
}

impl Upgrade {
    pub fn begin(home: &Path) -> Result<Upgrade> {
        let fresh = home.join("update");
        let _ = std::fs::remove_dir_all(&fresh);
        std::fs::create_dir_all(&fresh)?;
        Ok(Upgrade { home: home.into(), fresh })
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.fresh.join(name)
    }

    pub fn program(&self) -> PathBuf {
        self.file(PROGRAM)
    }

    pub fn check(&self, digest: impl Fn(&[u8]) -> Result<[u8; 32]>) -> Result<()> {
        let sums = std::fs::read_to_string(self.file(SUMS))?;
        let got: String = digest(&std::fs::read(self.file(PACK))?)?.map(|b| format!("{b:02x}")).concat();
        let listed = sums.lines().filter_map(|l| l.split_once("  ")).find(|(_, name)| *name == PACK);
        match listed {
            Some((sum, _)) if sum.eq_ignore_ascii_case(&got) => Ok(()),
            _ => Err(Error::other("the download is damaged")),
        }
    }

    pub fn swap(&self) -> Result<()> {
        let (now, before) = (self.home.join(PROGRAM), self.home.join(BEFORE));
        let _ = std::fs::remove_file(&before);
        std::fs::rename(&now, &before)?;
        if let Err(e) = std::fs::rename(self.program(), &now) {
            std::fs::rename(&before, &now)?;
            return Err(e);
        }
        let _ = std::fs::rename(self.file(ICON), self.home.join(ICON));
        Ok(())
    }
}

impl Drop for Upgrade {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.fresh);
    }
}

pub fn sweep(home: &Path) -> bool {
    let before = home.join(BEFORE);
    !before.exists() || std::fs::remove_file(before).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Place {
            let place = std::env::temp_dir().join(format!("pitterpat-upgrade-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&place);
            std::fs::create_dir_all(&place).unwrap();
            std::fs::write(place.join(PROGRAM), "old").unwrap();
            Place(place)
        }

        fn reads(&self, name: &str) -> Option<String> {
            std::fs::read_to_string(self.0.join(name)).ok()
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_download_that_does_not_match_its_checksum_is_refused() {
        let place = Place::new("sum");
        let up = Upgrade::begin(&place.0).unwrap();
        std::fs::write(up.file(PACK), "a zip").unwrap();
        let digest = |_: &[u8]| Ok([0xAB; 32]);
        let right = "ab".repeat(32);
        let sums = |text: String| {
            std::fs::write(up.file(SUMS), text).unwrap();
            up.check(digest).is_ok()
        };
        assert!(sums(format!("{}  other.zip\n{right}  {PACK}\n", "0".repeat(64))));
        assert!(!sums(format!("{right}  other.zip\n{}  {PACK}\n", "0".repeat(64))));
        assert!(!sums(format!("{right}  not-{PACK}\n")));
        assert!(!sums(format!("  {PACK}\n")));
        assert!(!sums(String::new()));
    }

    #[test]
    fn the_new_program_takes_the_place_of_the_old_one_and_nothing_is_left_over() {
        let place = Place::new("swap");
        let up = Upgrade::begin(&place.0).unwrap();
        std::fs::write(up.program(), "new").unwrap();
        up.swap().unwrap();
        drop(up);
        assert_eq!(place.reads(PROGRAM).as_deref(), Some("new"));
        assert_eq!(place.reads(BEFORE).as_deref(), Some("old"));
        assert!(sweep(&place.0) && sweep(&place.0));
        assert_eq!(std::fs::read_dir(&place.0).unwrap().count(), 1);
    }

    #[test]
    fn an_upgrade_that_goes_wrong_leaves_the_old_program_in_place() {
        let place = Place::new("back");
        let up = Upgrade::begin(&place.0).unwrap();
        assert!(up.swap().is_err());
        assert_eq!(place.reads(PROGRAM).as_deref(), Some("old"));
    }
}
