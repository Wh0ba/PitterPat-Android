use crate::menu::Order;
use crate::platform;
#[cfg(not(windows))]
use crate::settings::folder;
#[cfg(windows)]
use crate::upgrade::{PACK, SUMS, Upgrade};
use pitterpat_core::link::Version;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const RELEASES: &str = "https://github.com/RephlexZero/pitterpat/releases/latest";
const DOWNLOADS: &str = "https://github.com/RephlexZero/pitterpat/releases/download";
const HOUR: Duration = Duration::from_secs(3600);
const SETTLE_IN: Duration = Duration::from_secs(6);
#[cfg(not(windows))]
const INSTALLER: &str = include_str!("../../../install.sh");

#[derive(Clone, Debug)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Question {
    pub text: String,
    pub hint: String,
    pub yes: &'static str,
    pub no: &'static str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Update {
    #[default]
    None,
    Ready(Version),
    Working(Version),
    Failed(Version),
}

impl Update {
    pub fn version(self) -> Option<Version> {
        match self {
            Update::None => None,
            Update::Ready(v) | Update::Working(v) | Update::Failed(v) => Some(v),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Looked {
    #[default]
    NotYet,
    Looking,
    Newest,
    Unreachable,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Wanted {
    #[default]
    Offer,
    Show,
    Install,
}

pub struct News {
    pub update: Update,
    pub looked: Looked,
    wanted: Wanted,
    send: Sender<Order>,
    heard: Receiver<Order>,
    next_look: Instant,
}

impl News {
    pub fn new() -> News {
        let (send, heard) = channel();
        News {
            update: Update::None,
            looked: Looked::NotYet,
            wanted: Wanted::Offer,
            send,
            heard,
            next_look: Instant::now() + SETTLE_IN,
        }
    }

    pub fn orders(&self) -> impl Iterator<Item = Order> + '_ {
        self.heard.try_iter()
    }

    pub fn look(&mut self, now: Instant) {
        if now >= self.next_look {
            self.look_for(Wanted::Offer, now);
        }
    }

    pub fn look_for(&mut self, wanted: Wanted, now: Instant) {
        self.next_look = now + HOUR;
        self.wanted = wanted;
        if self.looked == Looked::Looking {
            return;
        }
        self.looked = Looked::Looking;
        self.aside(|| {
            Some(match newest() {
                Some(v) if v > Version::running() => Order::Found(v),
                newest => Order::NothingNewer { reached: newest.is_some() },
            })
        });
    }

    pub fn nothing_newer(&mut self, reached: bool) {
        self.looked = if reached { Looked::Newest } else { Looked::Unreachable };
        self.wanted = Wanted::Offer;
    }

    pub fn install_newest(&mut self, now: Instant) {
        match self.update {
            Update::None => self.look_for(Wanted::Install, now),
            _ => self.install(),
        }
    }

    pub fn wanted(&mut self) -> Wanted {
        std::mem::take(&mut self.wanted)
    }

    pub fn found(&mut self, version: Version) -> bool {
        self.looked = Looked::NotYet;
        let new = self.update.version().is_none_or(|v| v < version);
        if new && !matches!(self.update, Update::Working(_)) {
            self.update = Update::Ready(version);
        }
        new
    }

    pub fn offer(&self, version: Version) {
        let question = Question {
            text: format!("Pitterpat {version} is out. Update now? It takes a few seconds."),
            hint: format!("Pitterpat {version} is out. You can update from its tray menu."),
            yes: "Update",
            no: "Later",
        };
        self.aside(move || (platform::ask(&question) == Some(true)).then_some(Order::Update));
    }

    pub fn ask_to_start_with_computer(&self) {
        let question = Question {
            text: "Shall I start with your computer? You can change this in the tray menu.".into(),
            hint: "Pitterpat can start with your computer. Turn it on in the tray menu.".into(),
            yes: "Yes please",
            no: "No thanks",
        };
        self.aside(move || Some(Order::StartWithComputer(platform::ask(&question)?)));
    }

    pub fn install(&mut self) {
        let (Update::Ready(version) | Update::Failed(version)) = self.update else {
            return;
        };
        if !installed_here() {
            open_page(RELEASES.into());
            return;
        }
        self.update = Update::Working(version);
        self.aside(move || {
            Some(match run_installer(version) {
                Ok(()) if cfg!(windows) => Order::Restart,
                Ok(()) => Order::UpdateFailed,
                Err(e) => {
                    eprintln!("pitterpat: could not update: {e}");
                    Order::UpdateFailed
                }
            })
        });
    }

    pub fn failed(&mut self) {
        if let Update::Working(version) = self.update {
            self.update = Update::Failed(version);
        }
    }

    fn aside(&self, work: impl FnOnce() -> Option<Order> + Send + 'static) {
        let send = self.send.clone();
        std::thread::spawn(move || {
            if let Some(order) = work() {
                let _ = send.send(order);
            }
        });
    }
}

pub fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn newest() -> Option<Version> {
    let nowhere = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let asked = quiet(tool("curl"))
        .args([
            "-fsI",
            "--proto",
            "=https",
            "--max-time",
            "20",
            "-A",
            "pitterpat",
            "-o",
            nowhere,
            "-w",
            "%{redirect_url}",
        ])
        .arg(RELEASES)
        .stdout(Stdio::piped())
        .output()
        .ok()?;
    tagged(&String::from_utf8_lossy(&asked.stdout))
}

fn tagged(page: &str) -> Option<Version> {
    Version::parse(page.trim().rsplit_once("/releases/tag/")?.1)
}

fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "LOCALAPPDATA" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn installed_here() -> bool {
    let real = |p: &Path| p.canonicalize().ok();
    let here = std::env::current_exe().ok().and_then(|p| real(&p));
    here.is_some() && here == real(&place())
}

pub fn place() -> PathBuf {
    home().join(if cfg!(windows) {
        r"Programs\Pitterpat\pitterpat.exe"
    } else if cfg!(target_os = "macos") {
        "Applications/Pitterpat.app/Contents/MacOS/pitterpat"
    } else {
        ".local/bin/pitterpat"
    })
}

pub fn open_page(page: String) {
    std::thread::spawn(move || {
        if let Err(e) = platform::browse(&page) {
            eprintln!("pitterpat: could not open your browser: {e}");
        }
    });
}

pub fn finish(command: &mut Command) -> std::io::Result<()> {
    let status = command.status()?;
    let name = command.get_program().to_string_lossy();
    if status.success() { Ok(()) } else { Err(std::io::Error::other(format!("{name} said {status}"))) }
}

fn tool(name: &str) -> PathBuf {
    #[cfg(windows)]
    return platform::system_folder().join(format!("{name}.exe"));
    #[cfg(not(windows))]
    name.into()
}

#[cfg(windows)]
fn run_installer(version: Version) -> std::io::Result<()> {
    let program = place();
    let upgrade = Upgrade::begin(program.parent().unwrap_or(&program))?;
    fetch(&upgrade, version)?;
    let tried = quiet(upgrade.program()).arg("version").stdout(Stdio::piped()).output()?;
    if String::from_utf8_lossy(&tried.stdout).trim() != format!("pitterpat {version}") {
        return Err(std::io::Error::other("the new version does not start"));
    }
    upgrade.swap()
}

#[cfg(windows)]
pub fn sweep_up_after_an_update() {
    std::thread::spawn(|| {
        let program = place();
        let home = program.parent().unwrap_or(&program);
        for _ in 0..40 {
            if crate::upgrade::sweep(home) {
                return;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
}

#[cfg(windows)]
fn fetch(upgrade: &Upgrade, version: Version) -> std::io::Result<()> {
    for name in [PACK, SUMS] {
        let only = ["-fsSL", "--proto", "=https", "--max-time", "600", "-A", "pitterpat", "-o"];
        let from = format!("{DOWNLOADS}/v{version}/{name}");
        finish(quiet(tool("curl")).args(only).arg(upgrade.file(name)).arg(from))?;
    }
    upgrade.check(platform::sha256)?;
    finish(quiet(tool("tar")).arg("-xf").arg(upgrade.file(PACK)).arg("-C").arg(upgrade.file(".")))
}

#[cfg(not(windows))]
fn run_installer(version: Version) -> std::io::Result<()> {
    let script = folder().join("update.sh");
    std::fs::write(&script, INSTALLER)?;
    finish(&mut installer(&script, version))
}

#[cfg(not(windows))]
fn installer(script: &Path, version: Version) -> Command {
    let mut command = quiet(tool("sh"));
    command
        .arg(script)
        .env("PITTERPAT_FROM", format!("{DOWNLOADS}/v{version}"))
        .env_remove("PITTERPAT_ACTION");
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_version_is_read_from_where_github_sends_us() {
        let page = "https://github.com/RephlexZero/pitterpat/releases/tag/v0.2.1\n";
        assert_eq!(tagged(page), Some(Version([0, 2, 1])));
        assert_eq!(tagged("https://github.com/login"), None);
        assert_eq!(tagged(""), None);
    }

    #[test]
    fn one_version_is_offered_once() {
        let mut news = News::new();
        let v = Version([9, 0, 0]);
        assert!(news.found(v));
        assert!(!news.found(v));
        assert_eq!(news.update, Update::Ready(v));
        assert!(news.found(Version([9, 0, 1])));
    }

    #[test]
    fn a_visitor_who_asks_to_update_is_not_asked_again() {
        let mut news = News::new();
        news.looked = Looked::Looking;
        news.install_newest(Instant::now());
        assert_eq!(news.wanted(), Wanted::Install);
        assert_eq!(news.wanted(), Wanted::Offer);
        news.look_for(Wanted::Show, Instant::now());
        news.nothing_newer(true);
        assert_eq!((news.looked, news.wanted()), (Looked::Newest, Wanted::Offer));
    }

    #[test]
    fn a_failed_update_can_be_tried_again() {
        let mut news = News::new();
        news.failed();
        assert_eq!(news.update, Update::None);
        let v = Version([9, 0, 0]);
        news.update = Update::Working(v);
        news.failed();
        assert_eq!(news.update, Update::Failed(v));
    }

    #[cfg(not(windows))]
    #[test]
    fn an_update_installs_the_version_that_was_agreed_to_from_github_and_nothing_else() {
        let command = installer(Path::new("update"), Version([1, 2, 3]));
        let set: Vec<_> = command.get_envs().collect();
        let from = "https://github.com/RephlexZero/pitterpat/releases/download/v1.2.3";
        assert!(set.contains(&("PITTERPAT_FROM".as_ref(), Some(from.as_ref()))));
        assert!(set.contains(&("PITTERPAT_ACTION".as_ref(), None)), "an old wish to uninstall is kept");
    }

    #[test]
    fn updates_come_only_over_https() {
        assert!(RELEASES.starts_with("https://") && DOWNLOADS.starts_with("https://"));
    }

    #[test]
    fn no_hidden_powershell_is_started_because_antivirus_programs_take_it_for_malware() {
        let source = include_str!("news.rs").split("mod tests {").next().unwrap_or_default();
        for word in ["powershell", "Bypass", ".ps1"] {
            assert!(!source.contains(word), "news.rs mentions {word}");
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "downloads a release"]
    fn a_published_release_is_fetched_checked_and_unpacked() {
        let home = std::env::temp_dir().join(format!("pitterpat-fetch-{}", std::process::id()));
        let upgrade = Upgrade::begin(&home).unwrap();
        fetch(&upgrade, Version([0, 6, 0])).unwrap();
        let said = quiet(upgrade.program()).arg("version").stdout(Stdio::piped()).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&said.stdout).trim(), "pitterpat 0.6.0");
        drop(upgrade);
        std::fs::remove_dir(home).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_file_left_beside_the_program_is_never_run_in_place_of_a_system_tool() {
        for name in ["curl", "tar"] {
            assert!(tool(name).is_absolute() && tool(name).is_file(), "{:?}", tool(name));
        }
    }

    #[test]
    fn installers_fetch_the_files_that_a_release_publishes() {
        let release = include_str!("../../../.github/workflows/release.yml");
        let scripts = [include_str!("../../../install.sh"), include_str!("../../../install.ps1")].concat();
        for name in ["linux-x64", "linux-arm64", "macos-universal", "windows-x64"] {
            assert!(release.contains(&format!("name: {name},")), "{name} is not built");
            assert!(scripts.contains(&format!("pitterpat-{name}.")), "{name} is not installed by anyone");
        }
    }
}
