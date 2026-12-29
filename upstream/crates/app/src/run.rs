use crate::desk::Desk;
use crate::link::{self, Link, Status, Wish};
use crate::menu::{self, Order};
use crate::news::{self, News, Update, Wanted};
use crate::settings::{Settings, folder};
use crate::stage::{Failure, Frame, Stage};
use crate::{autostart, pointer};
use pitterpat_core::cursor::Cursor;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::look::Look;
use pitterpat_core::pet::{Input, Pet, Temper};
use pitterpat_core::raster::{Canvas, ground_to_screen, screen_to_ground};
use pitterpat_core::rig::Pose;
use pitterpat_core::voice;
use std::time::{Duration, Instant};

const ICON: usize = 32;
const VISIBLE_PIXELS: f32 = 0.3;
const HIDDEN_POLL: Duration = Duration::from_millis(500);
const GOOD_MANNERS: Duration = Duration::from_secs(20);

pub fn quit_file() -> std::path::PathBuf {
    folder().join("quit")
}

pub fn settings_file() -> std::path::PathBuf {
    folder().join("open-settings")
}

fn asked_with(file: std::path::PathBuf) -> bool {
    file.exists() && std::fs::remove_file(file).is_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Quit,
    Restart,
}

pub fn run(stage: &mut dyn Stage) -> Result<Ending, Failure> {
    let mut settings = Settings::load();
    let _guard = Borrowed;
    if settings.cursor.is_some() {
        point(settings.cursor);
    }
    let mut seen = Settings::changed_at();
    let _ = asked_with(quit_file());
    let _ = asked_with(settings_file());
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos() | 1);
    let mut pet = hatch(&settings, seed);
    let mut news = News::new();
    let mut canvas = Canvas::default();
    stage.film(settings.obs);
    let mut desk = stage.desk();
    let mut at = start(&desk, stage.pointer());
    let mut link = Link::resume(status(&settings, &news));
    refresh_tray(stage, &settings, &news);
    let mut last = Instant::now();
    let mut next = last;
    let mut chores = last;
    let ask_at = last + GOOD_MANNERS;
    let mut shown: Option<Picture> = None;

    loop {
        let now = Instant::now();
        if next > now {
            stage.wait(next - now)?;
        } else {
            stage.wait(Duration::ZERO)?;
        }

        let mut fresh = settings.clone();
        let mut changed = false;
        let mut orders = stage.orders();
        orders.extend(news.orders());
        for wish in link.iter().flat_map(Link::wishes) {
            match wish {
                Wish::Change(text) => fresh = fresh.with(&text),
                Wish::Do(order) => orders.push(order),
            }
        }
        for order in orders {
            match order {
                Order::Wear(look) => fresh.look = look,
                Order::Point(cursor) => fresh.cursor = cursor,
                Order::Follow(speed) => fresh.speed = speed,
                Order::Sound(on) => fresh.sound = on,
                Order::Pause(on) => fresh.paused = on,
                Order::Film(on) => fresh.obs = on,
                Order::StartWithComputer(on) => {
                    if let Err(e) = autostart::set(on) {
                        eprintln!("pitterpat: could not change start with computer: {e}");
                    }
                    changed = true;
                }
                Order::Perform(mood) if !pet.hidden() => pet.start(mood),
                Order::Perform(_) => {}
                Order::CheckForUpdates(on) => fresh.updates = on,
                Order::Found(version) => {
                    changed |= news.found(version);
                    let wanted = news.wanted();
                    if wanted == Wanted::Offer && fresh.offered < version {
                        news.offer(version);
                    }
                    fresh.offered = fresh.offered.max(version);
                    if wanted == Wanted::Install {
                        install(&mut news, link.as_ref());
                    }
                }
                Order::NothingNewer { reached } => {
                    news.nothing_newer(reached);
                    changed |= link.is_some();
                }
                Order::LookForUpdate => {
                    news.look_for(Wanted::Show, now);
                    changed = true;
                }
                Order::Update => {
                    install(&mut news, link.as_ref());
                    changed = true;
                }
                Order::UpdateNow => {
                    news.install_newest(now);
                    keep_link(&news, link.as_ref());
                    changed = true;
                }
                Order::UpdateFailed => {
                    news.failed();
                    link::forget_the_update();
                    changed = true;
                }
                Order::Settings => link = open_settings(status(&fresh, &news)),
                Order::Restart => return Ok(Ending::Restart),
                Order::Quit => return Ok(Ending::Quit),
            }
        }
        if fresh != settings {
            if let Err(e) = fresh.save() {
                eprintln!("pitterpat: could not save settings: {e}");
            }
            seen = Settings::changed_at();
        }

        let now = Instant::now();
        if now >= chores {
            chores = now + Duration::from_secs(1);
            if asked_with(quit_file()) {
                return Ok(Ending::Quit);
            }
            if asked_with(settings_file()) {
                link = open_settings(status(&fresh, &news));
            }
            if link.as_ref().is_some_and(Link::idle) {
                link = None;
            }
            let stamp = Settings::changed_at();
            if stamp != seen {
                seen = stamp;
                fresh = Settings::load();
            }
            if !settings.paused {
                desk = stage.desk();
            }
            if settings.updates {
                news.look(now);
            }
            if !settings.asked_to_start && now >= ask_at {
                fresh.asked_to_start = true;
                if !autostart::enabled() {
                    news.ask_to_start_with_computer();
                }
                if let Err(e) = fresh.save() {
                    eprintln!("pitterpat: could not save settings: {e}");
                }
                seen = Settings::changed_at();
            }
        }
        if fresh != settings {
            adopt(&mut pet, &settings, &fresh, seed);
            if settings.cursor != fresh.cursor {
                point(fresh.cursor);
            }
            if settings.obs != fresh.obs {
                stage.film(fresh.obs);
                desk = stage.desk();
                shown = None;
            }
            settings = fresh;
            changed = true;
        }
        if changed {
            refresh_tray(stage, &settings, &news);
            if let Some(l) = &link {
                l.tell(status(&settings, &news));
            }
        }

        let elapsed = (now - last).as_secs_f32();
        last = now;
        let pointer = stage.pointer();
        let goal = pointer.filter(|p| !desk.covered(*p));
        at = desk.settle(at.0, at.1);
        if pet.hidden()
            && desk.covered(at)
            && let Some(p) = goal
        {
            at = beside(&desk, p);
        }
        let Some(screen) = desk.at(at.0, at.1).map(|i| desk.screens[i]) else {
            next = now + HIDDEN_POLL;
            continue;
        };
        let reach = settings.look.pixels_per_unit() as f64 * screen.scale;
        if settings.paused || screen.covered {
            pet.hide();
        } else {
            pet.emerge();
        }
        let toward = goal
            .map(|p| screen_to_ground(vec2(((p.0 - at.0) / reach) as f32, ((p.1 - at.1) / reach) as f32)));
        let felt =
            Input { pointer: toward, clicked: stage.clicked(), held: stage.held(), scroll: stage.scrolled() };
        let travel = pet.update(elapsed, felt);
        let step: Vec2 = ground_to_screen(travel.extend(0.0));
        if travel != Vec2::ZERO {
            let wanted = (at.0 + step.x as f64 * reach, at.1 + step.y as f64 * reach);
            at = desk.walk(at, (step.x as f64 * reach, step.y as f64 * reach), goal);
            let short = vec2(((at.0 - wanted.0) / reach) as f32, ((at.1 - wanted.1) / reach) as f32);
            pet.nudge(screen_to_ground(short));
        }
        if pet.hidden() {
            if shown.take().is_some() {
                stage.hide();
            }
            pet.sounds();
            next = now + HIDDEN_POLL;
            continue;
        }
        if settings.sound {
            let heard = pet.sounds().next();
            if let Some(s) = heard {
                stage.sound(voice::wav(&voice::speak(pet.species, s)));
            }
        } else {
            pet.sounds();
        }

        let scale = (reach * screen.density) as f32;
        canvas.fit(scale);
        let left = at.0 - canvas.anchor.x as f64 / screen.density;
        let top = at.1 - canvas.anchor.y as f64 / screen.density;
        canvas.nudge = vec2(
            ((left - left.floor()) * screen.density) as f32,
            ((top - top.floor()) * screen.density) as f32,
        );
        let picture = Picture {
            pose: pet.pose(),
            look: settings.look,
            left,
            top,
            scale,
            puffs: pet.has_puffs(),
            second: chores,
        };
        if shown.as_ref().is_none_or(|s| picture.differs(s)) {
            pet.draw(&mut canvas, scale, settings.look.outline, true);
            stage.show(&Frame {
                canvas: &canvas,
                left: left.floor() as i32,
                top: top.floor() as i32,
                screen,
            })?;
            shown = Some(picture);
        }
        let pace = Duration::from_secs_f32(1.0 / pet.wanted_fps().min(settings.max_fps));
        next = (next + pace).max(now);
    }
}

struct Borrowed;

impl Drop for Borrowed {
    fn drop(&mut self) {
        let _ = pointer::take_off();
    }
}

fn point(cursor: Option<Cursor>) {
    if let Err(e) = cursor.map_or_else(pointer::forget, pointer::put_on) {
        eprintln!("pitterpat: {e}");
    }
}

struct Picture {
    pose: Pose,
    look: Look,
    left: f64,
    top: f64,
    scale: f32,
    puffs: bool,
    second: Instant,
}

impl Picture {
    fn differs(&self, from: &Picture) -> bool {
        self.puffs
            || from.puffs
            || (self.look, self.scale, self.second) != (from.look, from.scale, from.second)
            || (self.left - from.left).abs() + (self.top - from.top).abs() > 0.1
            || self.pose.apart(&from.pose) * self.scale > VISIBLE_PIXELS
    }
}

fn hatch(s: &Settings, seed: u32) -> Pet {
    let mut pet = Pet::new(s.look.species, s.look.coat, s.look.accessory, seed);
    pet.temper = temper(s);
    pet.tuck_away();
    pet
}

fn temper(s: &Settings) -> Temper {
    Temper { speed: s.speed, nap_after: s.nap_after }
}

fn adopt(pet: &mut Pet, old: &Settings, new: &Settings, seed: u32) {
    if old.look.species != new.look.species {
        *pet = hatch(new, seed);
    } else if (old.look.coat, old.look.accessory) != (new.look.coat, new.look.accessory) {
        pet.dress(new.look.coat, new.look.accessory);
    }
    pet.temper = temper(new);
}

fn beside(desk: &Desk, p: (f64, f64)) -> (f64, f64) {
    let near = (p.0 + 160.0, p.1 + 80.0);
    desk.at(p.0, p.1).map_or(near, |i| desk.screens[i].nearest(near.0, near.1))
}

fn start(desk: &Desk, pointer: Option<(f64, f64)>) -> (f64, f64) {
    let home = desk.screens.first().map_or((400.0, 400.0), |s| (s.x + s.w * 0.5, s.y + s.h * 0.6));
    match pointer {
        Some(p) => beside(desk, p),
        None => home,
    }
}

fn status(s: &Settings, news: &News) -> Status {
    Status {
        settings: s.clone(),
        starts: autostart::enabled(),
        installed: news::installed_here(),
        cursors: pointer::SUPPORTED,
        update: news.update,
        looked: news.looked,
    }
}

fn open_settings(status: Status) -> Option<Link> {
    match Link::open(status) {
        Ok(link) => {
            news::open_page(link.page());
            Some(link)
        }
        Err(e) => {
            eprintln!("pitterpat: could not open the settings page: {e}");
            None
        }
    }
}

fn install(news: &mut News, link: Option<&Link>) {
    news.install();
    keep_link(news, link);
}

fn keep_link(news: &News, link: Option<&Link>) {
    if let (Update::Working(_), Some(link)) = (news.update, link)
        && let Err(e) = link.keep_for_after_the_update()
    {
        eprintln!("pitterpat: the settings page will not reconnect by itself: {e}");
    }
}

fn refresh_tray(stage: &mut dyn Stage, s: &Settings, news: &News) {
    stage.tray(menu::build(s, news.update), menu::icon(s.look, ICON), ICON);
}
