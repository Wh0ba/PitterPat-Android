use pitterpat_core::link::{Address, IDLE_MINUTES, MARK, PROTOCOL, Version, pairs, query};

pub const NAPS: [(&str, f32); 5] =
    [("10 sec", 10.0), ("25 sec", 25.0), ("1 min", 60.0), ("5 min", 300.0), ("1 hour", 3600.0)];
pub const FRAMES: [(&str, f32); 4] = [("30", 30.0), ("60", 60.0), ("120", 120.0), ("240", 240.0)];
pub const IDLE: f64 = IDLE_MINUTES as f64 * 60_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Trying,
    Direct,
    OneWay,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Unknown,
    Asked,
    Restarting,
    Updated,
    SentToDownloads,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Look,
    Update,
}

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub address: Address,
    told: Pairs,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pairs(Vec<(String, String)>);

impl Pairs {
    pub fn put(&mut self, key: &str, value: &str) {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(known) => known.1 = value.into(),
            None => self.0.push((key.into(), value.into())),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| &v[..])
    }

    pub fn take(&mut self) -> Pairs {
        std::mem::take(self)
    }

    pub fn render(&self) -> String {
        query(self.0.iter().map(|(k, v)| (&k[..], &v[..])))
    }
}

impl App {
    pub fn parse(hash: &str) -> Option<App> {
        let hash = hash.trim_start_matches('#');
        let address = pairs(hash).find(|(key, _)| *key == MARK)?.1;
        let mut app = App { address: Address::parse(address)?, told: Pairs::default() };
        app.hear(hash);
        Some(app)
    }

    pub fn render(&self) -> String {
        format!("{MARK}={}&{}", self.address, self.told.render())
    }

    pub fn hear(&mut self, state: &str) {
        pairs(state).filter(|(key, _)| *key != MARK).for_each(|(key, value)| self.told.put(key, value));
    }

    pub fn get(&self, key: &str) -> &str {
        self.told.get(key).unwrap_or_default()
    }

    pub fn knows(&self, key: &str) -> bool {
        self.told.get(key).is_some()
    }

    pub fn is_on(&self, key: &str) -> bool {
        self.get(key) == "true"
    }

    pub fn version(&self) -> Version {
        Version::parse(self.get("version")).unwrap_or_default()
    }

    pub fn is_busy(&self) -> bool {
        self.get("looked") == "looking" || self.get("update") == "working"
    }
}

pub fn status(reach: Reach) -> &'static str {
    match reach {
        Reach::Trying => {
            "Connecting to Pitterpat on this computer. If your browser asks about your local network or apps on this device, choose Allow."
        }
        Reach::Direct => "Connected. Every change shows on your desktop straight away.",
        Reach::OneWay => {
            "Your changes reach the desktop, but this browser won’t let the page hear back. If it asked about your local network, allow that and try again. If it says it can’t connect, go back and choose Settings… from the tray again."
        }
        Reach::Lost => {
            "Pitterpat isn’t answering any more. Choose Settings… from its tray menu to connect again."
        }
    }
}

pub fn news(
    app: &App,
    outcome: Outcome,
    refused: bool,
    site: Version,
) -> (String, Option<(&'static str, Step)>) {
    let mine = app.version();
    let newest = Version::parse(app.get("newest"));
    let older = app.address.protocol < PROTOCOL || mine < site;
    let update = Some(("Update Pitterpat", Step::Update));
    match outcome {
        Outcome::Asked => {
            let text =
                "I’ve asked Pitterpat to update. Once it’s back, choose Settings… from its tray menu again.";
            return (text.into(), None);
        }
        Outcome::Restarting => return ("Pitterpat is starting again with its new version…".into(), None),
        Outcome::SentToDownloads => {
            let text =
                "This copy wasn’t put there by the installer, so I’ve opened its download page for you.";
            return (text.into(), None);
        }
        Outcome::Updated => return (format!("All done. You now have Pitterpat {mine}."), None),
        Outcome::Unknown => {}
    }
    match (app.get("update"), newest, app.get("looked")) {
        ("working", Some(v), _) => {
            (format!("Updating to {v}. Pitterpat closes for a moment and comes back."), None)
        }
        ("failed", Some(v), _) => (
            format!("Updating to {v} didn’t work. You still have {mine}."),
            Some(("Try again", Step::Update)),
        ),
        (_, _, "looking") => ("Looking for a newer version…".into(), None),
        (_, _, "unreachable") => {
            (format!("I couldn’t reach GitHub to look. You have {mine}."), Some(("Try again", Step::Look)))
        }
        ("ready", Some(v), _) if !refused => (format!("Pitterpat {v} is out. You have {mine}."), update),
        (_, None, "newest") if refused || older => (
            format!("Pitterpat {mine} is still the newest one to install. Please try again in a day or so."),
            None,
        ),
        _ if refused => (format!("Your Pitterpat {mine} doesn’t know that one yet."), update),
        _ if older => (
            format!("This page is newer than your Pitterpat {mine}, so a few things may be missing."),
            update,
        ),
        _ if app.address.protocol > PROTOCOL => (
            format!("Your Pitterpat {mine} is newer than this page. Reload the page to see everything."),
            None,
        ),
        (_, _, "newest") => {
            (format!("Pitterpat {mine} is the newest version."), Some(("Look again", Step::Look)))
        }
        _ => (format!("You have Pitterpat {mine}."), Some(("Look for a newer one", Step::Look))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "#app=1.5123.00112233445566778899aabbccddeeff&version=0.2.0&speed=1.5&sound=true";
    const HERE: Version = Version([0, 2, 0]);

    fn app(more: &str) -> App {
        App::parse(&format!("{HASH}&{more}")).unwrap()
    }

    #[test]
    fn an_app_is_only_found_in_an_address_that_has_one() {
        for hash in ["", "#", "#cat.ginger", "#app=1.2.3", "#install", "#app="] {
            assert_eq!(App::parse(hash), None, "{hash}");
        }
        let app = app("");
        assert!(app.is_on("sound") && app.get("speed") == "1.5" && !app.is_on("paused"));
        assert_eq!(App::parse(&app.render()), Some(app));
    }

    #[test]
    fn nobody_can_send_the_page_to_another_app_later() {
        let mut app = app("");
        let before = app.address.clone();
        app.hear("app = 1.80.ffffffffffffffffffffffffffffffff\nspeed = 2\n");
        assert!(app.address == before && app.get("speed") == "2");
    }

    #[test]
    fn an_older_app_is_offered_an_update_and_a_current_one_is_left_alone() {
        let step = |app: &App, site| news(app, Outcome::Unknown, false, site).1.map(|(_, step)| step);
        let mut old = app("looked=not-yet&update=none");
        assert_eq!(step(&old, HERE), Some(Step::Look));
        assert_eq!(step(&old, Version([0, 3, 0])), Some(Step::Update));
        old.address.protocol = PROTOCOL - 1;
        assert_eq!(step(&old, HERE), Some(Step::Update));
        old.hear("update = working\nnewest = 0.3.0\n");
        assert_eq!(step(&old, HERE), None);
        assert!(old.is_busy());
        old.hear("update = failed\n");
        assert_eq!(step(&old, HERE), Some(Step::Update));
    }

    #[test]
    fn a_look_the_app_does_not_know_is_explained() {
        let (text, button) = news(&app("looked=not-yet"), Outcome::Unknown, true, HERE);
        assert!(text.contains("doesn’t know") && button.is_some());
        let (text, button) = news(&app("looked=newest"), Outcome::Unknown, true, HERE);
        assert!(text.contains("still the newest") && button.is_none());
    }
}
