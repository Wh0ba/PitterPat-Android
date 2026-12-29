use crate::app::{App, FRAMES, IDLE, NAPS, Outcome, Pairs, Reach, Step, news, status};
use crate::page::{Shared, document, find, make, on, press, refresh, window};
use pitterpat_core::cursor::Cursor;
use pitterpat_core::link::{NOW, PACES, Version};
use pitterpat_core::look::Look;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Element, HtmlElement, RequestCache, RequestCredentials, RequestInit, Storage};

const KEPT: &str = "pitterpat-app";
const KEPT_DIRECT: &str = "pitterpat-app-direct";
const SETTLE: i32 = 900;
const LONGEST_UPDATE: f64 = 90_000.0;
const SWITCHES: [(&str, &str); 5] = [
    ("sound", "Sounds"),
    ("paused", "Paused"),
    ("updates", "Look for updates"),
    ("starts", "Start with this computer"),
    ("obs", "OBS mode"),
];

pub struct Panel {
    app: App,
    reach: Reach,
    outcome: Outcome,
    refused: bool,
    changed: Pairs,
    look: Look,
    cursor: Option<Cursor>,
    turn: u32,
    watching: bool,
    wants_update: bool,
    last_told: f64,
}

impl Panel {
    pub fn arrive(hash: &str) -> Option<Panel> {
        if is_inside_another_page() {
            return None;
        }
        let fresh = App::parse(hash);
        if fresh.is_some() {
            let _ = window().history().ok()?.replace_state_with_url(&JsValue::NULL, "", Some("./"));
        }
        let kept = || App::parse(&storage()?.get_item(KEPT).ok()??);
        let is_fresh = fresh.is_some();
        let app = fresh.or_else(kept)?;
        if is_fresh {
            keep(KEPT_DIRECT, "");
        }
        let look = Look::parse(app.get("look")).unwrap_or_default();
        let cursor = cursor_of(&app);
        let mut panel = Panel {
            app,
            reach: Reach::Trying,
            outcome: Outcome::Unknown,
            refused: false,
            changed: Pairs::default(),
            look,
            cursor,
            turn: 0,
            watching: false,
            wants_update: false,
            last_told: js_sys::Date::now(),
        };
        panel.keep();
        Some(panel)
    }

    pub fn wears(&self) -> (Look, Option<Cursor>) {
        (self.look, self.cursor)
    }

    fn keep(&mut self) {
        keep(KEPT, &self.app.render());
    }
}

fn is_inside_another_page() -> bool {
    let parent = window().parent().ok().flatten();
    parent.is_none_or(|p| !js_sys::Object::is(p.as_ref(), window().as_ref()))
}

fn storage() -> Option<Storage> {
    window().session_storage().ok()?
}

fn keep(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

fn cursor_of(app: &App) -> Option<Cursor> {
    let code = app.get("cursor");
    Cursor::parse(code).ok().filter(|_| app.is_on("cursors") && !["", "off"].contains(&code))
}

pub fn open(page: &Shared) {
    if page.borrow().panel.is_none() {
        return;
    }
    if let Some(body) = document().body() {
        let _ = body.class_list().add_1("connected");
    }
    document().set_title("Pitterpat settings");
    let _ = find::<Element>("panel").remove_attribute("hidden");
    offer_numbers(page, "paces", "speed", &PACES);
    offer_numbers(page, "naps", "nap_after", &NAPS);
    offer_numbers(page, "frames", "max_fps", &FRAMES);
    offer_switches(page);
    let p = page.clone();
    on(&find::<HtmlElement>("step"), "click", move |_: web_sys::Event| {
        let step = next_step(&p);
        take(&p, step);
    });
    let p = page.clone();
    on(&find::<HtmlElement>("retry"), "click", move |_: web_sys::Event| connect(&p));
    on(&find::<HtmlElement>("leave"), "click", move |_: web_sys::Event| {
        if let Some(s) = storage() {
            let _ = s.remove_item(KEPT);
        }
        let _ = window().location().reload();
    });
    let p = page.clone();
    on(&window(), "focus", move |_: web_sys::Event| {
        if with(&p, |panel| panel.reach) == Some(Reach::Direct) {
            watch(&p, 0);
        }
    });
    connect(page);
}

fn with<T>(page: &Shared, run: impl FnOnce(&mut Panel) -> T) -> Option<T> {
    page.borrow_mut().panel.as_mut().map(run)
}

fn offer_numbers(page: &Shared, row: &str, key: &'static str, options: &[(&'static str, f32)]) {
    let row: Element = find(row);
    for &(name, value) in options {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("data-key", key);
        let _ = button.set_attribute("data-value", &value.to_string());
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| change(&page, key, value.to_string()));
        let _ = row.append_child(&button);
    }
}

fn offer_switches(page: &Shared) {
    let row: Element = find("switches");
    for (key, name) in SWITCHES {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute("role", "switch");
        let _ = button.set_attribute("data-key", key);
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| {
            let on = !with(&page, |p| p.app.is_on(key)).unwrap_or_default();
            if key == "starts" {
                with(&page, |p| p.app.hear(&format!("{key}={on}")));
                ask_for(&page, key, &on.to_string());
            } else {
                change(&page, key, on.to_string());
            }
        });
        let _ = row.append_child(&button);
    }
}

fn each(selector: &str, mut run: impl FnMut(Element)) {
    let found = document().query_selector_all(selector).ok();
    let count = found.as_ref().map_or(0, |f| f.length());
    let elements = (0..count).filter_map(|i| found.as_ref()?.item(i)?.dyn_into::<Element>().ok());
    elements.for_each(&mut run);
}

fn show(id: &str, on: bool) {
    let _ = find::<Element>(id).toggle_attribute_with_force("hidden", !on);
}

fn say(id: &str, text: &str) {
    let place: Element = find(id);
    if place.text_content().as_deref() != Some(text) {
        place.set_text_content(Some(text));
    }
}

fn draw(page: &Shared) {
    let mut page = page.borrow_mut();
    let Some(p) = page.panel.as_mut() else {
        return;
    };
    p.keep();
    let lost = p.reach == Reach::Lost;
    let restarting = p.outcome == Outcome::Restarting && !lost;
    say("reach", if restarting { "One moment, this page reconnects by itself." } else { status(p.reach) });
    show("retry", matches!(p.reach, Reach::OneWay | Reach::Lost));
    show("news", !lost);
    let (text, step) = news(&p.app, p.outcome, p.refused, Version::running());
    say("news-text", &text);
    show("step", step.is_some());
    if let Some((label, step)) = step {
        say("step", label);
        let kind = if step == Step::Update { "update" } else { "look" };
        let _ = find::<Element>("step").set_attribute("data-step", kind);
    }
    if let Some(body) = document().body() {
        let _ = body.class_list().toggle_with_force("lost", lost);
    }
    each("#controls, .choose, .ask", |part| {
        let _ = part.toggle_attribute_with_force("inert", lost);
    });
    each("#controls [data-value]", |b| {
        let (key, value) = (b.get_attribute("data-key"), b.get_attribute("data-value"));
        press(&b, value.as_deref() == Some(p.app.get(&key.unwrap_or_default())));
    });
    each("#controls [role=switch]", |b| {
        let key = b.get_attribute("data-key").unwrap_or_default();
        let _ = b.set_attribute("aria-checked", if p.app.is_on(&key) { "true" } else { "false" });
        let _ = b.toggle_attribute_with_force("hidden", !p.app.knows(&key));
    });
    show("no-cursors", !p.app.is_on("cursors"));
}

fn change(page: &Shared, key: &str, value: String) {
    with(page, |p| {
        p.app.hear(&format!("{key}={value}"));
        p.changed.put(key, &value);
        p.turn += 1;
        p.refused = false;
    });
    draw(page);
    let all = with(page, |p| p.changed.render()).unwrap_or_default();
    tell(page, "set", all);
}

fn ask_for(page: &Shared, key: &str, value: &str) {
    draw(page);
    tell(page, "do", format!("{key}={value}"));
}

pub fn perform(page: &Shared, name: &str) {
    if page.borrow().panel.is_some() {
        ask_for(page, "perform", name);
    }
}

pub fn dress(page: &Shared) {
    let (look, cursor) = (page.borrow().look, page.borrow().cursor);
    let Some((old_look, old_cursor, cursors)) =
        with(page, |p| (p.look, p.cursor, p.app.is_on("cursors") && p.app.knows("cursor")))
    else {
        return;
    };
    with(page, |p| (p.look, p.cursor) = (look, cursor));
    if look != old_look {
        change(page, "look", look.code());
    }
    if cursor != old_cursor && cursors {
        change(page, "cursor", cursor.map_or("off".into(), |c| c.code()));
    }
}

fn tell(page: &Shared, what: &'static str, text: String) {
    let Some((reach, url, quiet_for)) = with(page, |p| {
        let now = js_sys::Date::now();
        let quiet_for = now - std::mem::replace(&mut p.last_told, now);
        (p.reach, p.app.address.url(what), quiet_for)
    }) else {
        return;
    };
    match reach {
        Reach::Direct => {
            let page = page.clone();
            spawn_local(async move {
                let turn = with(&page, |p| p.turn);
                match talk(&url, Some(&text)).await {
                    Some(state) if what == "set" && with(&page, |p| p.turn) == turn => {
                        adopt(&page, &state);
                    }
                    Some(_) if what == "do" => watch(&page, SETTLE),
                    Some(_) => {}
                    None => lose(&page),
                }
            });
        }
        Reach::OneWay if quiet_for > IDLE => lose(page),
        Reach::Trying | Reach::OneWay => {
            let _ = window().location().assign(&format!("{url}?{text}"));
        }
        Reach::Lost => {}
    }
}

fn lose(page: &Shared) {
    with(page, |p| p.reach = Reach::Lost);
    draw(page);
}

fn adopt(page: &Shared, state: &str) {
    let worn = with(page, |p| {
        let changed = p.changed.take();
        p.app.hear(state);
        p.refused |= changed.get("look").is_some_and(|look| look != p.app.get("look"));
        p.look = Look::parse(p.app.get("look")).unwrap_or(p.look);
        p.cursor = if p.app.is_on("cursors") { cursor_of(&p.app) } else { p.cursor };
        p.wears()
    });
    let Some((look, cursor)) = worn else {
        return;
    };
    let differs = (page.borrow().look, page.borrow().cursor) != (look, cursor);
    if differs {
        {
            let mut page = page.borrow_mut();
            page.look = look;
            page.cursor = cursor;
        }
        refresh(page);
    }
    draw(page);
}

fn connect(page: &Shared) {
    let Some(url) = with(page, |p| {
        p.reach = Reach::Trying;
        p.outcome = Outcome::Unknown;
        p.app.address.url("state")
    }) else {
        return;
    };
    draw(page);
    let page = page.clone();
    spawn_local(async move {
        let state = talk(&url, None).await;
        let was_direct = storage().and_then(|s| s.get_item(KEPT_DIRECT).ok()?).is_some_and(|v| !v.is_empty());
        with(&page, |p| {
            p.reach = match (&state, was_direct) {
                (Some(_), _) => Reach::Direct,
                (None, true) => Reach::Lost,
                (None, false) => Reach::OneWay,
            }
        });
        let Some(state) = state else {
            return draw(&page);
        };
        keep(KEPT_DIRECT, "yes");
        let waiting = with(&page, |p| p.changed.render());
        match waiting.filter(|w| !w.is_empty()) {
            Some(changes) => tell(&page, "set", changes),
            None => adopt(&page, &state),
        }
        draw(&page);
    });
}

fn next_step(page: &Shared) -> Option<Step> {
    with(page, |p| news(&p.app, p.outcome, p.refused, Version::running()).1.map(|(_, step)| step))?
}

fn take(page: &Shared, step: Option<Step>) {
    let Some(step) = step else {
        return;
    };
    let elsewhere = with(page, |p| p.reach != Reach::Direct).unwrap_or_default();
    with(page, |p| {
        p.wants_update = step == Step::Update;
        p.outcome = if p.wants_update && elsewhere { Outcome::Asked } else { Outcome::Unknown };
        p.app.hear("looked=looking");
    });
    ask_for(page, if step == Step::Update { "update" } else { "look_for_update" }, NOW);
}

fn watch(page: &Shared, first: i32) {
    if with(page, |p| std::mem::replace(&mut p.watching, true)) != Some(false) {
        return;
    }
    let page = page.clone();
    spawn_local(async move {
        let until = js_sys::Date::now() + LONGEST_UPDATE;
        let before = with(&page, |p| p.app.version()).unwrap_or_default();
        let mut wait = first;
        loop {
            sleep(wait).await;
            wait = SETTLE;
            let Some((url, turn)) = with(&page, |p| (p.app.address.url("state"), p.turn)) else {
                return;
            };
            let state = talk(&url, None).await;
            let late = js_sys::Date::now() > until;
            let updating = with(&page, |p| p.wants_update || p.app.get("update") == "working");
            match state {
                Some(state) => {
                    if with(&page, |p| p.turn) == Some(turn) {
                        adopt(&page, &state);
                    }
                    with(&page, |p| {
                        if p.app.version() > before {
                            p.outcome = Outcome::Updated;
                            p.refused = false;
                        } else if p.outcome == Outcome::Restarting {
                            p.outcome = Outcome::Unknown;
                        }
                    });
                    if late || !with(&page, |p| p.app.is_busy()).unwrap_or_default() {
                        break;
                    }
                }
                None if updating == Some(true) && !late => {
                    with(&page, |p| p.outcome = Outcome::Restarting);
                }
                None => {
                    with(&page, |p| p.reach = Reach::Lost);
                    break;
                }
            }
            draw(&page);
        }
        with(&page, |p| {
            p.watching = false;
            let asked = std::mem::take(&mut p.wants_update);
            if asked && p.app.get("update") == "ready" && !p.app.is_on("installed") {
                p.outcome = Outcome::SentToDownloads;
            }
        });
        draw(&page);
    });
}

async fn sleep(milliseconds: i32) {
    let wake = js_sys::Promise::new(&mut |done, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, milliseconds);
    });
    let _ = JsFuture::from(wake).await;
}

async fn talk(url: &str, change: Option<&str>) -> Option<String> {
    let how = RequestInit::new();
    how.set_cache(RequestCache::NoStore);
    how.set_credentials(RequestCredentials::Omit);
    if let Some(text) = change {
        how.set_method("POST");
        how.set_body(&text.into());
    }
    let reply = JsFuture::from(window().fetch_with_str_and_init(url, &how)).await.ok()?;
    let reply: web_sys::Response = reply.dyn_into().ok()?;
    let text = JsFuture::from(reply.text().ok()?).await.ok()?;
    text.as_string().filter(|_| reply.ok())
}
