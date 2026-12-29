use crate::menu::{Item, Order};
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, Submenu};
use std::sync::mpsc::Sender;

pub struct Critter {
    items: Vec<Item>,
    icon: ksni::Icon,
    orders: Sender<Order>,
}

pub struct Tray {
    handle: Option<Handle<Critter>>,
    orders: Sender<Order>,
}

impl Tray {
    pub fn new(orders: Sender<Order>) -> Tray {
        Tray { handle: None, orders }
    }

    pub fn update(&mut self, items: Vec<Item>, pixels: Vec<u32>, side: usize) {
        let icon = ksni::Icon {
            width: side as i32,
            height: side as i32,
            data: pixels
                .iter()
                .flat_map(|p| {
                    let [r, g, b, a] = p.to_le_bytes();
                    [a, r, g, b]
                })
                .collect(),
        };
        if let Some(h) = &self.handle {
            h.update(|t| {
                t.items = items;
                t.icon = icon;
            });
            return;
        }
        let critter = Critter { items, icon, orders: self.orders.clone() };
        match critter.assume_sni_available(true).spawn() {
            Ok(h) => self.handle = Some(h),
            Err(e) => eprintln!("pitterpat: no tray here ({e}), use the pitterpat command instead"),
        }
    }
}

impl ksni::Tray for Critter {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "pitterpat".into()
    }

    fn title(&self) -> String {
        "Pitterpat".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![self.icon.clone()]
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        self.items.iter().map(render).collect()
    }
}

fn render(item: &Item) -> MenuItem<Critter> {
    match item {
        Item::Line => MenuItem::Separator,
        Item::Group(label, items) => Submenu {
            label: label.clone(),
            submenu: items.iter().map(render).collect(),
            ..Default::default()
        }
        .into(),
        Item::Pick(label, checked, order) | Item::Tick(label, checked, order) => {
            let order = *order;
            CheckmarkItem {
                label: label.clone(),
                checked: *checked,
                activate: Box::new(move |t: &mut Critter, _| {
                    let _ = t.orders.send(order);
                }),
                ..Default::default()
            }
            .into()
        }
        Item::Act(label, order) => {
            let order = *order;
            StandardItem {
                label: label.clone(),
                activate: Box::new(move |t: &mut Critter, _| {
                    let _ = t.orders.send(order);
                }),
                ..Default::default()
            }
            .into()
        }
    }
}
