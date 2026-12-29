use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use pitterpat_core::raster::Canvas;
use std::time::Duration;

pub type Failure = Box<dyn std::error::Error>;

pub const FILMS: bool = cfg!(windows);

pub struct Frame<'a> {
    pub canvas: &'a Canvas,
    pub left: i32,
    pub top: i32,
    pub screen: Screen,
}

pub trait Stage {
    fn desk(&mut self) -> Desk;
    fn pointer(&mut self) -> Option<(f64, f64)>;
    fn clicked(&mut self) -> bool;
    fn held(&self) -> bool;
    fn scrolled(&mut self) -> f32;
    fn show(&mut self, frame: &Frame) -> Result<(), Failure>;
    fn hide(&mut self);
    fn film(&mut self, _on: bool) {}
    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize);
    fn orders(&mut self) -> Vec<Order>;
    fn wait(&mut self, time: Duration) -> Result<(), Failure>;
    fn sound(&mut self, wav: Vec<u8>);
}
