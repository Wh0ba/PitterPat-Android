use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, ImageBitmap, MessageEvent, Worker,
    WorkerOptions, WorkerType,
};

pub struct View {
    pub element: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    size: (f64, f64),
    pub stale: bool,
}

impl View {
    pub fn new(element: HtmlCanvasElement) -> Option<View> {
        let context = element.get_context("2d").ok()??.dyn_into::<CanvasRenderingContext2d>().ok()?;
        context.set_global_composite_operation("copy").ok()?;
        Some(View { element, context, size: (0.0, 0.0), stale: false })
    }

    pub fn show(&mut self, picture: &ImageBitmap) {
        if self.stale {
            self.renew();
        }
        let (wide, tall) = (picture.width(), picture.height());
        if (self.element.width(), self.element.height()) != (wide, tall) {
            self.element.set_width(wide);
            self.element.set_height(tall);
            let _ = self.context.set_global_composite_operation("copy");
        }
        let _ = self.context.draw_image_with_image_bitmap(picture, 0.0, 0.0);
        picture.close();
    }

    fn renew(&mut self) {
        self.stale = false;
        let copy = self.element.clone_node().ok().and_then(|n| n.dyn_into::<HtmlCanvasElement>().ok());
        let Some(fresh) = copy.and_then(View::new) else {
            return;
        };
        if self.element.replace_with_with_node_1(&fresh.element).is_ok() {
            self.element = fresh.element;
            self.context = fresh.context;
        }
    }

    pub fn settle(&self) {
        let Some(area) = self.element.parent_element().map(|e| e.get_bounding_client_rect()) else {
            return;
        };
        move_to(&self.element, snap(area.left()) - area.left(), snap(area.top()) - area.top());
    }

    pub fn fit(&mut self, wide: f64, tall: f64) {
        if (self.size.0 - wide).abs() > 0.01 || (self.size.1 - tall).abs() > 0.01 {
            self.size = (wide, tall);
            let style = self.element.style();
            let _ = style.set_property("width", &format!("{wide}px"));
            let _ = style.set_property("height", &format!("{tall}px"));
        }
    }
}

pub struct Helper {
    worker: Worker,
    _hear: Closure<dyn FnMut(MessageEvent)>,
    pub ready: bool,
}

impl Helper {
    pub fn hire(hear: impl FnMut(MessageEvent) + 'static) -> Option<Helper> {
        let document = web_sys::window()?.document()?;
        let link = |which: &str| document.query_selector(which).ok()??.get_attribute("href");
        let at = format!(
            "worker.js?js={}&wasm={}",
            link("link[rel=modulepreload]")?,
            link("link[rel=preload][as=fetch]")?
        );
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker = Worker::new_with_options(&at, &options).ok()?;
        let hear = Closure::<dyn FnMut(MessageEvent)>::new(hear);
        worker.set_onmessage(Some(hear.as_ref().unchecked_ref()));
        Some(Helper { worker, _hear: hear, ready: false })
    }

    pub fn tell(&self, parts: &[JsValue]) {
        let _ = self.worker.post_message(&parts.iter().collect::<Array>());
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.terminate();
    }
}

fn snap(v: f64) -> f64 {
    let density = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
    (v * density).round() / density
}

pub fn move_to(element: &HtmlElement, x: f64, y: f64) {
    let _ = element.style().set_property("transform", &format!("translate({x:.4}px,{y:.4}px)"));
}
