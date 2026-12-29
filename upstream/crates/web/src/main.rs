#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod app;
#[cfg(target_arch = "wasm32")]
mod hand;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod pace;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(target_arch = "wasm32")]
mod panel;
#[cfg(target_arch = "wasm32")]
mod view;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod words;

#[cfg(target_arch = "wasm32")]
fn main() {
    if web_sys::window().is_some() {
        page::open();
    } else {
        hand::open();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("the website is built with `trunk serve` from crates/web");
}
