use crate::news::Update;
use crate::settings::Settings;
use crate::stage::FILMS;
use crate::{autostart, pointer};
use pitterpat_core::animals::Species;
use pitterpat_core::cursor::{Colour, Cursor, Shape};
use pitterpat_core::link::{PACES, Version};
use pitterpat_core::look::Look;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::wear::Accessory;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Wear(Look),
    Point(Option<Cursor>),
    Follow(f32),
    Sound(bool),
    Pause(bool),
    Film(bool),
    StartWithComputer(bool),
    Perform(Mood),
    CheckForUpdates(bool),
    Found(Version),
    NothingNewer { reached: bool },
    LookForUpdate,
    Update,
    UpdateNow,
    UpdateFailed,
    Restart,
    Settings,
    Quit,
}

#[derive(Clone, Debug)]
pub enum Item {
    Line,
    Group(String, Vec<Item>),
    Pick(String, bool, Order),
    Tick(String, bool, Order),
    Act(String, Order),
}

pub fn build(s: &Settings, update: Update) -> Vec<Item> {
    let look = s.look;
    let coats = look.species.blueprint().coats;
    let animals = Species::ALL
        .into_iter()
        .map(|a| {
            let new = Look { species: a, coat: 0, ..look };
            Item::Pick(a.habits().name.into(), a == look.species, Order::Wear(new))
        })
        .collect();
    let coat = coats
        .iter()
        .enumerate()
        .map(|(i, c)| {
            Item::Pick(title(c.name), i == look.coat % coats.len(), Order::Wear(Look { coat: i, ..look }))
        })
        .collect();
    let wear = Accessory::ALL
        .into_iter()
        .map(|a| Item::Pick(title(a.id()), a == look.accessory, Order::Wear(Look { accessory: a, ..look })))
        .collect();
    let size = [("Tiny", 64), ("Small", 80), ("Medium", 96), ("Large", 128), ("Huge", 176)]
        .into_iter()
        .map(|(n, px)| Item::Pick(n.into(), px == look.size, Order::Wear(Look { size: px, ..look })))
        .collect();
    let outline = Outline::ALL
        .into_iter()
        .map(|o| Item::Pick(title(o.id()), o == look.outline, Order::Wear(Look { outline: o, ..look })))
        .collect();
    let paces = PACES
        .into_iter()
        .map(|(n, speed)| Item::Pick(n.into(), speed == s.speed, Order::Follow(speed)))
        .collect();
    let habits = look.species.habits();
    let tricks = habits.moves.iter().map(|m| Item::Act(m.label.into(), Order::Perform(m.mood))).collect();
    let starts = autostart::enabled();
    let mut menu = vec![
        Item::Act("Settings…".into(), Order::Settings),
        Item::Group(format!("Ask the {} to", habits.name.to_lowercase()), tricks),
        Item::Line,
        Item::Group("Animal".into(), animals),
        Item::Group("Coat".into(), coat),
        Item::Group("Accessory".into(), wear),
        Item::Group("Size".into(), size),
        Item::Group("Outline".into(), outline),
        Item::Group("Follow speed".into(), paces),
        Item::Line,
        Item::Tick("Sounds".into(), s.sound, Order::Sound(!s.sound)),
        Item::Tick("Start with computer".into(), starts, Order::StartWithComputer(!starts)),
        Item::Tick("Check for updates".into(), s.updates, Order::CheckForUpdates(!s.updates)),
        Item::Tick("Pause".into(), s.paused, Order::Pause(!s.paused)),
        Item::Line,
        Item::Act("Quit".into(), Order::Quit),
    ];
    if FILMS {
        menu.insert(menu.len() - 3, Item::Tick("OBS mode".into(), s.obs, Order::Film(!s.obs)));
    }
    if pointer::SUPPORTED {
        menu.insert(8, Item::Group("Cursor".into(), cursors(s.cursor)));
    }
    let news = match update {
        Update::None => return menu,
        Update::Ready(v) => format!("Update to {v}"),
        Update::Working(v) => format!("Updating to {v}…"),
        Update::Failed(v) => format!("Updating to {v} failed, try again"),
    };
    menu.splice(0..0, [Item::Act(news, Order::Update), Item::Line]);
    menu
}

fn cursors(now: Option<Cursor>) -> Vec<Item> {
    let mut items = vec![Item::Pick("Normal".into(), now.is_none(), Order::Point(None))];
    for shape in Shape::ALL {
        items.push(Item::Line);
        for colour in Colour::ALL {
            let c = Cursor { shape, colour };
            let name = format!("{} {}", title(colour.id()), shape.id());
            items.push(Item::Pick(name, now == Some(c), Order::Point(Some(c))));
        }
    }
    items
}

pub fn title(id: &str) -> String {
    let mut out = String::new();
    for (i, word) in id.split('-').enumerate() {
        if i > 0 {
            out.push(' ');
            out.push_str(word);
        } else {
            out.extend(word.chars().next().map(|c| c.to_ascii_uppercase()));
            out.push_str(word.get(1..).unwrap_or(""));
        }
    }
    out
}

pub fn icon(look: Look, side: usize) -> Vec<u32> {
    let pet = Pet::new(look.species, look.coat, look.accessory, 3);
    let mut canvas = Canvas::default();
    pet.draw_portrait(&mut canvas, side as f32 * 1.12, look.outline);
    let [x0, y0, x1, y1] = canvas.solid_bounds();
    let cx = (x0 + x1) as i64 / 2;
    let top = (y0 as i64 - 1).max((y0 + y1) as i64 / 2 - side as i64 / 2);
    let mut out = vec![0; side * side];
    for y in 0..side as i64 {
        for x in 0..side as i64 {
            let (sx, sy) = (cx - side as i64 / 2 + x, top + y);
            if (0..canvas.width as i64).contains(&sx) && (0..canvas.height as i64).contains(&sy) {
                out[(y * side as i64 + x) as usize] = canvas.pixels[sy as usize * canvas.width + sx as usize];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_one_choice_is_picked_in_every_group() {
        let s = Settings::default();
        for item in build(&s, Update::None) {
            if let Item::Group(name, items) = item
                && !name.starts_with("Ask")
            {
                let picked = items.iter().filter(|i| matches!(i, Item::Pick(_, true, _))).count();
                assert_eq!(picked, 1, "{name}");
            }
        }
    }

    #[test]
    fn news_of_an_update_comes_first() {
        let v = Version([0, 9, 0]);
        let first = |update| match build(&Settings::default(), update).swap_remove(0) {
            Item::Act(name, Order::Update) => name,
            other => panic!("{other:?}"),
        };
        assert_eq!(first(Update::Ready(v)), "Update to 0.9.0");
        assert_eq!(first(Update::Failed(v)), "Updating to 0.9.0 failed, try again");
    }

    #[test]
    fn settings_come_first_when_there_is_no_news() {
        let first = build(&Settings::default(), Update::None).swap_remove(0);
        assert!(matches!(first, Item::Act(name, Order::Settings) if name == "Settings…"));
    }

    #[test]
    fn icons_fill_a_good_part_of_the_square() {
        for species in Species::ALL {
            let look = Look { species, ..Look::default() };
            let filled = icon(look, 32).iter().filter(|p| **p >> 24 > 128).count();
            assert!(filled > 250, "{} {filled}", species.id());
        }
    }

    #[test]
    fn titles_read_well() {
        assert_eq!(title("party-hat"), "Party hat");
    }

    #[test]
    fn obs_mode_is_offered_only_where_it_works() {
        for obs in [false, true] {
            let menu = build(&Settings { obs, ..Settings::default() }, Update::None);
            let ticks: Vec<_> = menu
                .into_iter()
                .filter_map(|item| match item {
                    Item::Tick(name, on, Order::Film(next)) => Some((name, on, next)),
                    _ => None,
                })
                .collect();
            let wanted = FILMS.then(|| ("OBS mode".to_string(), obs, !obs));
            assert_eq!(ticks, Vec::from_iter(wanted));
        }
    }
}
