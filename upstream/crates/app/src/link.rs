use crate::menu::Order;
use crate::news::{Looked, Update};
use crate::platform;
use crate::settings::{Settings, folder};
use crate::stage::FILMS;
use pitterpat_core::link::{
    Address, CHANGEABLE, HIDE, IDLE_MINUTES, MARK, NOW, PROTOCOL, Version, pairs, query, slug,
};
use pitterpat_core::moves::Mood;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const SITE: &str = env!("CARGO_PKG_HOMEPAGE");
const IDLE: Duration = Duration::from_secs(IDLE_MINUTES as u64 * 60);
const PATIENCE: Duration = Duration::from_secs(2);
const RESUME_WITHIN: Duration = Duration::from_secs(600);
const MOST_VISITORS: usize = 8;
const MOST_HEAD: usize = 16 * 1024;
const MOST_HEADERS: usize = 64;
const MOST_BODY: usize = 2048;

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Change(String),
    Do(Order),
}

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub settings: Settings,
    pub starts: bool,
    pub installed: bool,
    pub cursors: bool,
    pub update: Update,
    pub looked: Looked,
}

impl Status {
    fn render(&self) -> String {
        let settings = self.settings.render();
        let mut out: String = allowed(&settings).map(|(k, v)| format!("{k} = {v}\n")).collect();
        let (update, newest) = match self.update {
            Update::None => ("none", None),
            Update::Ready(v) => ("ready", Some(v)),
            Update::Working(v) => ("working", Some(v)),
            Update::Failed(v) => ("failed", Some(v)),
        };
        let looked = match self.looked {
            Looked::NotYet => "not-yet",
            Looked::Looking => "looking",
            Looked::Newest => "newest",
            Looked::Unreachable => "unreachable",
        };
        for (key, value) in [
            ("protocol", PROTOCOL.to_string()),
            ("version", Version::running().to_string()),
            ("system", std::env::consts::OS.into()),
            ("cursors", self.cursors.to_string()),
            ("starts", self.starts.to_string()),
            ("installed", self.installed.to_string()),
            ("looked", looked.into()),
            ("update", update.into()),
        ] {
            out += &format!("{key} = {value}\n");
        }
        newest.map_or(out.clone(), |v| format!("{out}newest = {v}\n"))
    }
}

fn allowed(text: &str) -> impl Iterator<Item = (&str, &str)> {
    pairs(text).filter(|(key, _)| CHANGEABLE.contains(key) && (FILMS || *key != "obs"))
}

struct Room {
    address: Address,
    origin: String,
    status: Mutex<Status>,
    used: Mutex<Instant>,
    closed: AtomicBool,
    visitors: AtomicUsize,
    wishes: Sender<Wish>,
}

pub struct Link {
    room: Arc<Room>,
    site: String,
    heard: Receiver<Wish>,
}

impl Link {
    pub fn open(status: Status) -> io::Result<Link> {
        let mut secret = [0; 16];
        platform::random(&mut secret)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let address = Address::new(listener.local_addr()?.port(), secret);
        let site = std::env::var("PITTERPAT_SITE").ok().filter(|s| !s.is_empty());
        Ok(Link::listen(listener, address, site.unwrap_or_else(|| SITE.into()), status))
    }

    pub fn resume(status: Status) -> Option<Link> {
        let file = resume_file();
        let kept = std::fs::read_to_string(&file).ok()?;
        let age = std::fs::metadata(&file).and_then(|m| m.modified()).ok()?.elapsed().ok();
        let _ = std::fs::remove_file(file);
        let (address, site) = kept.trim().split_once(' ')?;
        let address = Address::parse(address).filter(|_| age.is_some_and(|a| a < RESUME_WITHIN))?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, address.port)).ok()?;
        Some(Link::listen(listener, address, site.into(), status))
    }

    fn listen(listener: TcpListener, address: Address, site: String, status: Status) -> Link {
        let (wishes, heard) = channel();
        let room = Arc::new(Room {
            address,
            origin: origin(&site),
            status: Mutex::new(status),
            used: Mutex::new(Instant::now()),
            closed: AtomicBool::new(false),
            visitors: AtomicUsize::new(0),
            wishes,
        });
        let shared = room.clone();
        std::thread::spawn(move || receive(&listener, &shared));
        Link { room, site, heard }
    }

    pub fn page(&self) -> String {
        let state = lock(&self.room.status).render();
        format!("{}#{MARK}={}&{}", self.site, self.room.address, query(pairs(&state)))
    }

    pub fn wishes(&self) -> impl Iterator<Item = Wish> + '_ {
        self.heard.try_iter()
    }

    pub fn tell(&self, status: Status) {
        *lock(&self.room.status) = status;
    }

    pub fn idle(&self) -> bool {
        lock(&self.room.used).elapsed() > IDLE
    }

    pub fn keep_for_after_the_update(&self) -> io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        forget_the_update();
        options.open(resume_file())?.write_all(format!("{} {}", self.room.address, self.site).as_bytes())
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.room.closed.store(true, Ordering::SeqCst);
        let here = SocketAddr::from((Ipv4Addr::LOCALHOST, self.room.address.port));
        let _ = TcpStream::connect_timeout(&here, PATIENCE);
    }
}

pub fn forget_the_update() {
    let _ = std::fs::remove_file(resume_file());
}

fn resume_file() -> PathBuf {
    folder().join("settings-page")
}

fn origin(site: &str) -> String {
    let host_at = site.find("://").map_or(0, |i| i + 3);
    let end = site[host_at..].find('/').map_or(site.len(), |i| host_at + i);
    site[..end].to_ascii_lowercase()
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn receive(listener: &TcpListener, room: &Arc<Room>) {
    while let Ok((stream, _)) = listener.accept() {
        if room.closed.load(Ordering::SeqCst) {
            return;
        }
        if room.visitors.fetch_add(1, Ordering::SeqCst) >= MOST_VISITORS {
            room.visitors.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let room = room.clone();
        std::thread::spawn(move || {
            let _ = serve(stream, &room);
            room.visitors.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

fn serve(mut stream: TcpStream, room: &Room) -> io::Result<()> {
    stream.set_write_timeout(Some(PATIENCE))?;
    let Some(request) = Request::read(&mut stream) else {
        return stream.shutdown(Shutdown::Both);
    };
    let reply = room.answer(&request);
    stream.write_all(reply.render(&room.origin).as_bytes())?;
    stream.shutdown(Shutdown::Write)
}

struct Request {
    method: String,
    path: String,
    query: String,
    hosts: Vec<String>,
    origins: Vec<String>,
    body: String,
}

impl Request {
    fn read(stream: &mut TcpStream) -> Option<Request> {
        let until = Instant::now() + PATIENCE;
        let mut seen = Vec::new();
        let head_end = loop {
            if let Some(at) = seen.windows(4).position(|w| w == b"\r\n\r\n") {
                break at;
            }
            if seen.len() > MOST_HEAD {
                return None;
            }
            more(stream, &mut seen, until)?;
        };
        let head = std::str::from_utf8(&seen[..head_end]).ok().filter(|h| h.len() <= MOST_HEAD)?;
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, target, version) = (first.next()?, first.next()?, first.next()?);
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let headers: Vec<(&str, &str)> =
            lines.map(|l| l.split_once(':').map(|(k, v)| (k, v.trim()))).collect::<Option<_>>()?;
        let named = |name: &str| -> Vec<String> {
            let same = headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name));
            same.map(|(_, v)| v.to_string()).collect()
        };
        let sound = version.starts_with("HTTP/1.")
            && first.next().is_none()
            && headers.len() <= MOST_HEADERS
            && named("transfer-encoding").is_empty();
        let length = match named("content-length").as_slice() {
            [] => 0,
            [one] => one.parse().ok()?,
            _ => return None,
        };
        if !sound || length > MOST_BODY {
            return None;
        }
        let mut request = Request {
            method: method.into(),
            path: path.into(),
            query: query.into(),
            hosts: named("host"),
            origins: named("origin"),
            body: String::new(),
        };
        let body_at = head_end + 4;
        while seen.len() < body_at + length {
            more(stream, &mut seen, until)?;
        }
        request.body = String::from_utf8(seen[body_at..body_at + length].to_vec()).ok()?;
        Some(request)
    }
}

fn more(stream: &mut TcpStream, seen: &mut Vec<u8>, until: Instant) -> Option<()> {
    let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
    stream.set_read_timeout(Some(left)).ok()?;
    let mut part = [0; 2048];
    let count = stream.read(&mut part).ok().filter(|n| *n > 0)?;
    seen.extend_from_slice(&part[..count]);
    Some(())
}

struct Reply {
    status: &'static str,
    body: String,
    welcome: bool,
}

const FORBIDDEN: Reply = Reply { status: "403 Forbidden", body: String::new(), welcome: false };
const NOTHING_HERE: Reply = Reply { status: "404 Not Found", body: String::new(), welcome: false };
const STAY_ON_THE_PAGE: Reply = Reply { status: "204 No Content", body: String::new(), welcome: true };

impl Reply {
    fn render(&self, origin: &str) -> String {
        let mut head =
            format!("HTTP/1.1 {}\r\nConnection: close\r\nCache-Control: no-store\r\n", self.status);
        if self.welcome {
            head += &format!(
                "Access-Control-Allow-Origin: {origin}\r\n\
                 Access-Control-Allow-Methods: GET, POST\r\n\
                 Access-Control-Allow-Headers: Content-Type\r\n\
                 Access-Control-Allow-Private-Network: true\r\n\
                 Vary: Origin\r\n"
            );
        }
        if !self.status.starts_with("204") {
            head += &format!(
                "Content-Type: text/plain; charset=utf-8\r\n\
                 X-Content-Type-Options: nosniff\r\n\
                 Content-Length: {}\r\n",
                self.body.len()
            );
        }
        format!("{head}\r\n{}", self.body)
    }
}

impl Room {
    fn answer(&self, r: &Request) -> Reply {
        let right_place = matches!(&r.hosts[..], [host] if *host == self.address.host());
        let right_site = matches!(&r.origins[..], []) || r.origins[..] == [self.origin.as_str()];
        if !right_place || !right_site {
            return FORBIDDEN;
        }
        let mut steps = r.path.split('/');
        let (Some(""), Some(token), Some(what), None) =
            (steps.next(), steps.next(), steps.next(), steps.next())
        else {
            return NOTHING_HERE;
        };
        if !same_secret(token, &self.address.token) || !["state", "set", "do"].contains(&what) {
            return NOTHING_HERE;
        }
        *lock(&self.used) = Instant::now();
        let state = || Reply { status: "200 OK", body: lock(&self.status).render(), welcome: true };
        match (r.method.as_str(), what) {
            ("OPTIONS", _) if !r.origins.is_empty() => STAY_ON_THE_PAGE,
            ("GET", "state") => state(),
            ("POST", "set") => {
                self.change(&r.body);
                state()
            }
            ("GET", "set") => {
                self.change(&r.query);
                STAY_ON_THE_PAGE
            }
            ("POST", "do") => {
                self.act(&r.body);
                STAY_ON_THE_PAGE
            }
            ("GET", "do") => {
                self.act(&r.query);
                STAY_ON_THE_PAGE
            }
            _ => NOTHING_HERE,
        }
    }

    fn change(&self, text: &str) {
        let change = query(allowed(text));
        if !change.is_empty() {
            let mut status = lock(&self.status);
            status.settings = status.settings.with(&change);
            let _ = self.wishes.send(Wish::Change(change));
        }
    }

    fn act(&self, text: &str) {
        let species = lock(&self.status).settings.look.species;
        let trick = |name: &str| match name {
            HIDE => Some(Mood::Hide),
            _ => species.habits().moves.iter().find(|m| slug(m.label) == name).map(|m| m.mood),
        };
        let order = pairs(text).find_map(|pair| match pair {
            ("perform", name) => trick(name).map(Order::Perform),
            ("starts", "true") => Some(Order::StartWithComputer(true)),
            ("starts", "false") => Some(Order::StartWithComputer(false)),
            ("look_for_update", NOW) => Some(Order::LookForUpdate),
            ("update", NOW) => Some(Order::UpdateNow),
            _ => None,
        });
        if let Some(order) = order {
            let _ = self.wishes.send(Wish::Do(order));
        }
    }
}

fn same_secret(given: &str, ours: &str) -> bool {
    let differing =
        given.bytes().zip(ours.bytes()).fold(0, |all, (a, b)| std::hint::black_box(all | (a ^ b)));
    given.len() == ours.len() && differing == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::animals::Species;
    use pitterpat_core::look::Look;

    const OURS: &str = "https://pets.example";

    fn link() -> Link {
        let mut secret = [0; 16];
        platform::random(&mut secret).unwrap();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = Address::new(listener.local_addr().unwrap().port(), secret);
        Link::listen(listener, address, format!("{OURS}/pitterpat/"), Status::default())
    }

    fn send(link: &Link, raw: &str) -> String {
        let mut stream = TcpStream::connect(link.room.address.host()).unwrap();
        stream.set_read_timeout(Some(PATIENCE * 3)).unwrap();
        let _ = stream.write_all(raw.as_bytes());
        let mut reply = String::new();
        let _ = stream.read_to_string(&mut reply);
        reply
    }

    fn ask(link: &Link, method: &str, to: &str, headers: &str, body: &str) -> String {
        let (host, token) = (link.room.address.host(), &link.room.address.token);
        let length = body.len();
        send(
            link,
            &format!(
                "{method} /{token}/{to} HTTP/1.1\r\nHost: {host}\r\n{headers}Content-Length: {length}\r\n\r\n{body}"
            ),
        )
    }

    fn from_ours() -> String {
        format!("Origin: {OURS}\r\n")
    }

    fn is_refused(reply: &str, status: &str) -> bool {
        reply.starts_with(&format!("HTTP/1.1 {status} "))
            && reply.ends_with("\r\n\r\n")
            && !reply.contains("Access-Control")
    }

    #[test]
    fn our_page_reads_the_state_and_changes_it() {
        let link = link();
        let state = ask(&link, "GET", "state", &from_ours(), "");
        assert!(state.starts_with("HTTP/1.1 200 "), "{state}");
        assert!(state.contains(&format!("Access-Control-Allow-Origin: {OURS}\r\n")));
        for line in ["speed = 1\n", "protocol = 1\n", "update = none\n", "starts = false\n"] {
            assert!(state.contains(line), "{line} is missing from {state}");
        }
        assert!(!state.contains("offered") && !state.contains("asked_to_start"));
        let changed = ask(&link, "POST", "set", &from_ours(), "speed = 1.5\nlook = fox.arctic");
        assert!(changed.contains("speed = 1.5\n") && changed.contains("look = fox.arctic."), "{changed}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("speed=1.5&look=fox.arctic".into())]);
    }

    #[test]
    fn values_are_kept_within_bounds_and_unknown_keys_go_nowhere() {
        let link = link();
        let odd = "speed = 900\nmax_fps = -4\nlook = ../../secrets\noffered = 9.9.9\nrun = rm\n";
        let state = ask(&link, "POST", "set", &from_ours(), odd);
        assert!(state.contains("speed = 2\n") && state.contains("max_fps = 10\n"), "{state}");
        assert!(state.contains(&format!("look = {}\n", Look::default().code())));
        let heard: Vec<_> = link.wishes().collect();
        assert_eq!(heard, [Wish::Change("speed=900&max_fps=-4&look=../../secrets".into())]);
        ask(&link, "POST", "set", &from_ours(), "offered = 9.9.9");
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn obs_mode_reaches_the_page_only_where_it_works() {
        let link = link();
        let state = ask(&link, "GET", "state", &from_ours(), "");
        assert_eq!(state.contains("obs = false\n"), FILMS, "{state}");
        ask(&link, "POST", "set", &from_ours(), "obs = true");
        let wanted = FILMS.then(|| Wish::Change("obs=true".into()));
        assert_eq!(link.wishes().collect::<Vec<_>>(), Vec::from_iter(wanted));
    }

    #[test]
    fn a_plain_link_works_and_leaves_the_page_where_it_is() {
        let link = link();
        let reply = ask(&link, "GET", "set?speed=0.5&sound=true", "", "");
        assert!(reply.starts_with("HTTP/1.1 204 "), "{reply}");
        let reply = ask(&link, "GET", "do?starts=true", "", "");
        assert!(reply.starts_with("HTTP/1.1 204 "), "{reply}");
        let heard: Vec<_> = link.wishes().collect();
        let starts = Wish::Do(Order::StartWithComputer(true));
        assert_eq!(heard, [Wish::Change("speed=0.5&sound=true".into()), starts]);
    }

    #[test]
    fn it_performs_every_trick_of_its_animal_and_no_others() {
        let link = link();
        for species in Species::ALL {
            let look = Look { species, coat: 0, ..Look::default() };
            link.tell(Status { settings: Settings { look, ..Settings::default() }, ..Status::default() });
            for m in species.habits().moves {
                ask(&link, "POST", "do", &from_ours(), &format!("perform = {}", slug(m.label)));
                assert_eq!(link.wishes().last(), Some(Wish::Do(Order::Perform(m.mood))), "{}", m.label);
            }
        }
        for junk in ["perform = explode", "perform", "update = later", "quit = now", "starts = maybe", ""] {
            ask(&link, "POST", "do", &from_ours(), junk);
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn browsers_may_ask_first_but_only_for_our_page() {
        let link = link();
        let asking =
            "Access-Control-Request-Method: POST\r\nAccess-Control-Request-Private-Network: true\r\n";
        let reply = ask(&link, "OPTIONS", "set", &(from_ours() + asking), "");
        assert!(reply.starts_with("HTTP/1.1 204 "), "{reply}");
        assert!(reply.contains("Access-Control-Allow-Private-Network: true\r\n"));
        let reply = ask(&link, "OPTIONS", "set", &format!("Origin: https://evil.example\r\n{asking}"), "");
        assert!(is_refused(&reply, "403"), "{reply}");
        assert!(is_refused(&ask(&link, "OPTIONS", "set", asking, ""), "404"));
    }

    #[test]
    fn other_websites_are_turned_away_even_with_the_token() {
        let link = link();
        let twice = format!("Origin: {OURS}\r\nOrigin: {OURS}\r\n");
        for headers in [
            "Origin: https://evil.example\r\n",
            "Origin: null\r\n",
            "Origin: http://pets.example\r\n",
            "Origin: https://pets.example.evil.example\r\n",
            "Origin:\r\n",
            &twice,
        ] {
            for (method, to) in [("GET", "state"), ("POST", "set"), ("GET", "set?speed=2"), ("POST", "do")] {
                let reply = ask(&link, method, to, headers, "speed = 2");
                assert!(is_refused(&reply, "403"), "{headers} {method} {to}: {reply}");
            }
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn another_name_for_this_computer_is_turned_away() {
        let link = link();
        let Address { port, token, .. } = &link.room.address;
        let right = format!("Host: 127.0.0.1:{port}\r\n");
        for hosts in [
            String::new(),
            format!("Host: localhost:{port}\r\n"),
            format!("Host: evil.example:{port}\r\n"),
            "Host: 127.0.0.1\r\n".into(),
            format!("{right}Host: evil.example\r\n"),
        ] {
            let reply = send(&link, &format!("GET /{token}/state HTTP/1.1\r\n{hosts}\r\n"));
            assert!(is_refused(&reply, "403"), "{hosts}: {reply}");
        }
        let reply = send(&link, &format!("GET /{token}/state HTTP/1.1\r\n{right}\r\n"));
        assert!(reply.starts_with("HTTP/1.1 200 "));
    }

    #[test]
    fn nothing_happens_without_the_token() {
        let link = link();
        let (host, token) = (link.room.address.host(), link.room.address.token.clone());
        let mut close = token.clone().into_bytes();
        close[31] ^= 1;
        let close = String::from_utf8(close).unwrap();
        for path in [
            "/".into(),
            "/state".into(),
            "//state".into(),
            format!("/{close}/state"),
            format!("/{}/state", &token[..31]),
            format!("/{token}0/state"),
            format!("/{token}"),
            format!("/{token}/"),
            format!("/{token}/settings.conf"),
            format!("/{token}/../state"),
            format!("/{token}/state/"),
            format!("x/{token}/state"),
        ] {
            let reply = send(&link, &format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
            assert!(is_refused(&reply, "404"), "{path}: {reply}");
        }
        for (method, to) in [("PUT", "set"), ("DELETE", "state"), ("POST", "state"), ("get", "state")] {
            assert!(is_refused(&ask(&link, method, to, &from_ours(), ""), "404"), "{method} {to}");
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn oversized_and_muddled_requests_are_dropped() {
        let link = link();
        let (host, token) = (link.room.address.host(), link.room.address.token.clone());
        let start = format!("POST /{token}/set HTTP/1.1\r\nHost: {host}\r\n");
        for raw in [
            format!("{start}X: {}\r\n\r\n", "x".repeat(MOST_HEAD)),
            format!("{start}{}\r\n", "X: y\r\n".repeat(MOST_HEADERS)),
            format!("{start}Content-Length: {}\r\n\r\nspeed = 2", MOST_BODY + 1),
            format!("{start}Content-Length: 9\r\nContent-Length: 9\r\n\r\nspeed = 2"),
            format!("{start}Content-Length: -9\r\n\r\nspeed = 2"),
            format!("{start}Transfer-Encoding: chunked\r\n\r\n9\r\nspeed = 2\r\n0\r\n\r\n"),
            format!("{start}no colon here\r\n\r\n"),
            "GET\r\n\r\n".into(),
            "\r\n\r\n".into(),
        ] {
            assert_eq!(send(&link, &raw), "", "{}", raw.chars().take(200).collect::<String>());
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn a_silent_or_dripping_client_holds_nobody_up_and_is_let_go() {
        let link = link();
        let host = link.room.address.host();
        let silent = TcpStream::connect(&host).unwrap();
        let mut dripping = TcpStream::connect(&host).unwrap();
        let began = Instant::now();
        let state = ask(&link, "GET", "state", &from_ours(), "");
        assert!(state.starts_with("HTTP/1.1 200 ") && began.elapsed() < PATIENCE / 2);
        while began.elapsed() < PATIENCE * 2 && dripping.write_all(b"x").is_ok() {
            std::thread::sleep(PATIENCE / 20);
        }
        assert!(began.elapsed() < PATIENCE * 2, "a client that never finishes is still connected");
        silent.set_read_timeout(Some(PATIENCE)).unwrap();
        assert!(matches!((&silent).read(&mut [0; 8]), Ok(0) | Err(_)));
        assert!(began.elapsed() < PATIENCE * 2);
    }

    #[test]
    fn a_crowd_of_silent_clients_is_kept_small() {
        let link = link();
        let host = link.room.address.host();
        let crowd: Vec<_> = (0..MOST_VISITORS * 3).map(|_| TcpStream::connect(&host).unwrap()).collect();
        let begun = Instant::now();
        while link.room.visitors.load(Ordering::SeqCst) < MOST_VISITORS && begun.elapsed() < PATIENCE {
            std::thread::yield_now();
        }
        assert_eq!(link.room.visitors.load(Ordering::SeqCst), MOST_VISITORS);
        drop(crowd);
        while !ask(&link, "GET", "state", "", "").starts_with("HTTP/1.1 200 ") {
            assert!(begun.elapsed() < PATIENCE * 3, "nobody gets in after a crowd");
        }
    }

    #[test]
    fn only_our_page_keeps_it_open_and_closing_it_frees_the_port() {
        let link = link();
        let long_ago = Instant::now().checked_sub(IDLE * 2).unwrap();
        *lock(&link.room.used) = long_ago;
        let host = link.room.address.host();
        send(&link, &format!("GET /state HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        ask(&link, "GET", "state", "Origin: https://evil.example\r\n", "");
        assert!(link.idle());
        ask(&link, "GET", "state", &from_ours(), "");
        assert!(!link.idle());
        drop(link);
        let begun = Instant::now();
        while TcpStream::connect(&host).is_ok() {
            assert!(begun.elapsed() < PATIENCE, "still listening after it was closed");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn the_page_is_given_the_state_in_its_own_address() {
        let link = link();
        let page = link.page();
        let (site, hash) = page.split_once('#').unwrap();
        assert_eq!(site, format!("{OURS}/pitterpat/"));
        assert!(hash.bytes().all(|b| b.is_ascii_alphanumeric() || b"=&.-_".contains(&b)), "{hash}");
        let told: Vec<_> = pairs(hash).collect();
        assert_eq!(told[0], (MARK, link.room.address.to_string().as_str()));
        assert!(told.contains(&("speed", "1")) && told.contains(&("update", "none")));
    }

    #[test]
    fn every_link_has_its_own_secret() {
        let [a, b] = [link(), link()].map(|l| l.room.address.token.clone());
        assert_ne!(a, b);
        assert!(same_secret(&a, &a) && !same_secret(&a, &b) && !same_secret("", &a) && !same_secret(&a, ""));
    }

    #[test]
    fn the_origin_is_the_site_without_its_path() {
        assert_eq!(origin(SITE), "https://rephlexzero.github.io");
        assert_eq!(origin("http://127.0.0.1:8080/a/b"), "http://127.0.0.1:8080");
        assert_eq!(origin("http://LOCALHOST:8080"), "http://localhost:8080");
    }
}
