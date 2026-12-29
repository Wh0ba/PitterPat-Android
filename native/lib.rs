mod catalog;
mod motion;

use pitterpat_core::{
    animals::Species,
    cursor::{Colour, Cursor, Shape},
    glam::vec2,
    pet::{Input, Pet, Temper},
    raster::{Canvas, Outline, ground_to_screen, screen_to_ground},
    voice,
    wear::Accessory,
};
use std::{
    collections::HashMap,
    ffi::{CString, c_char, c_void},
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

struct Scene {
    pet: Pet,
    canvas: Canvas,
    motion: motion::Motion,
}

fn finite(v: f32, fallback: f32) -> f32 {
    if v.is_finite() { v } else { fallback }
}

fn screen(x: f32, y: f32) -> pitterpat_core::glam::Vec2 {
    screen_to_ground(vec2(
        finite(x, 0.0).clamp(-512., 512.),
        finite(y, 0.0).clamp(-512., 512.),
    ))
}

fn straight(p: u32) -> u32 {
    let a = p >> 24;
    if a == 0 {
        return 0;
    }
    if a == 255 {
        return 0xff000000 | (p & 255) << 16 | (p & 0xff00) | (p >> 16) & 255;
    }
    let channel = |c: u32| (((c & 255) * 255 + a / 2) / a).min(255);
    a << 24 | channel(p) << 16 | channel(p >> 8) << 8 | channel(p >> 16)
}

fn convert(canvas: &mut Canvas) -> [f32; 4] {
    let mut bounds = [canvas.width, canvas.height, 0, 0];
    for (y, row) in canvas.pixels.chunks_exact_mut(canvas.width).enumerate() {
        let mut l = canvas.width;
        let mut r = 0;
        for (x, p) in row.iter_mut().enumerate() {
            if *p != 0 {
                *p = straight(*p);
                if *p != 0 {
                    l = l.min(x);
                    r = x + 1;
                }
            }
        }
        if r != 0 {
            bounds[0] = bounds[0].min(l);
            bounds[1] = bounds[1].min(y);
            bounds[2] = bounds[2].max(r);
            bounds[3] = y + 1;
        }
    }
    if bounds[2] == 0 {
        [0.; 4]
    } else {
        bounds.map(|n| n as f32)
    }
}

impl Scene {
    fn new(species: i32, coat: i32, accessory: i32, seed: i32) -> Option<Self> {
        let species = *Species::ALL.get(species as usize)?;
        // Catalog IDs are stable; the removed pig must not be constructible.
        if species.id() == "pig" { return None; }
        let accessory = *Accessory::ALL.get(accessory as usize)?;
        if coat as usize >= species.blueprint().coats.len() {
            return None;
        }
        let pet = Pet::new(species, coat as usize, accessory, (seed as u32).max(1));
        Some(Scene {
            pet,
            canvas: Canvas::default(),
            motion: motion::Motion::default(),
        })
    }

    fn step(
        &mut self,
        seconds: f32,
        dx: f32,
        dy: f32,
        flags: i32,
        scroll: f32,
        speed: f32,
        nap: f32,
        trick: i32,
        scale: i32,
        outline: i32,
        sound: bool,
    ) -> ([f32; 14], Vec<i16>) {
        let pet = &mut self.pet;
        pet.temper = Temper {
            speed: finite(speed, 1.).clamp(0.3, 2.),
            nap_after: finite(nap, 25.).clamp(3., 3600.),
        };
        let tilt = self.motion.advance(seconds);
        let held = flags & 4 != 0;
        let clicked = flags & 2 != 0;
        if flags & 8 != 0 {
            self.motion.reset();
            pet.hide();
        } else {
            pet.emerge();
            if let Some(r) = self.motion.take_reaction() {
                if !held {
                    pet.device_shake(r.level, screen(r.direction[0], r.direction[1]));
                }
            } else if !self.motion.reacting() || held || clicked {
                if let Some(m) = pet.species.habits().moves.get(trick as usize) {
                    pet.start(m.mood);
                }
            }
        }
        let reacting = self.motion.reacting() && !held && !clicked;
        let tilting = tilt[0].hypot(tilt[1]) > 0.03 && flags & 8 == 0 && !held && !clicked && !reacting;
        pet.set_device_slide(if tilting { screen(tilt[0], tilt[1]) } else { vec2(0., 0.) });
        let input = Input {
            pointer: (flags & 1 != 0 && !reacting && !tilting).then(|| screen(dx, dy)),
            clicked,
            held,
            scroll: finite(scroll, 0.).clamp(-24., 24.),
        };
        let travel = pet.update(finite(seconds, 0.), input);
        let shift = ground_to_screen(travel.extend(0.));
        let heard = pet.sounds().next();
        let audio = if let Some(s) = heard.filter(|_| sound && !pet.hidden()) {
            voice::speak(pet.species, s)
        } else {
            Vec::new()
        };
        let mut info = [0f32; 14];
        info[0] = shift.x;
        info[1] = shift.y;
        info[6] = pet.wanted_fps();
        if pet.hidden() {
            info[7] = 1.;
        } else {
            let outline = Outline::ALL
                .get(outline as usize)
                .copied()
                .unwrap_or_default();
            let c = &mut self.canvas;
            pet.draw(c, scale.clamp(48, 240) as f32, outline, flags & 16 != 0);
            info[2] = c.width as f32;
            info[3] = c.height as f32;
            info[4] = c.anchor.x;
            info[5] = c.anchor.y;
            info[8..12].copy_from_slice(&convert(c));
            info[12] = c.crown.x;
            info[13] = c.crown.y;
        }
        (info, audio)
    }
}

type Instance = Arc<Mutex<Scene>>;
static SCENES: LazyLock<Mutex<HashMap<i64, Instance>>> = LazyLock::new(Mutex::default);
static NEXT: AtomicU32 = AtomicU32::new(1);

fn lookup(handle: i64) -> Option<Instance> {
    SCENES.lock().ok()?.get(&handle).cloned()
}

type Object = *mut c_void;
type Env = *const *const *const c_void;

unsafe fn slot(env: Env, index: usize) -> *const c_void {
    unsafe { *(*env).add(index) }
}

unsafe fn write_array<T>(env: Env, array: Object, data: &[T], setter: usize) -> bool {
    if array.is_null() {
        return false;
    }
    unsafe {
        let len: unsafe extern "system" fn(Env, Object) -> i32 =
            std::mem::transmute(slot(env, 171));
        if len(env, array) < data.len() as i32 {
            return false;
        }
        if !data.is_empty() {
            let set: unsafe extern "system" fn(Env, Object, i32, i32, *const T) =
                std::mem::transmute(slot(env, setter));
            set(env, array, 0, data.len() as i32, data.as_ptr());
        }
    }
    true
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_create(
    _: Env,
    _: Object,
    species: i32,
    coat: i32,
    accessory: i32,
    seed: i32,
) -> i64 {
    let Some(scene) = Scene::new(species, coat, accessory, seed) else {
        return 0;
    };
    let Ok(mut registry) = SCENES.lock() else {
        return 0;
    };
    let mut id = NEXT.fetch_add(1, Ordering::Relaxed) as i64;
    while id == 0 || registry.contains_key(&id) {
        id = NEXT.fetch_add(1, Ordering::Relaxed) as i64;
    }
    registry.insert(id, Arc::new(Mutex::new(scene)));
    id
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_destroy(_: Env, _: Object, h: i64) {
    if let Ok(mut registry) = SCENES.lock() {
        registry.remove(&h);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_nudge(_: Env, _: Object, h: i64, dx: f32, dy: f32) {
    if let Some(scene) = lookup(h)
        && let Ok(mut s) = scene.lock()
    {
        s.pet.nudge(screen(dx, dy));
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_motion(
    _: Env, _: Object, h: i64, x: f32, y: f32, z: f32, ns: i64,
    sensitivity: f32, shake: u8, gravity: u8, cooldown: f32,
) -> i32 {
    if let Some(scene) = lookup(h)
        && let Ok(mut s) = scene.lock()
    {
        return s.motion.sample([x,y,z], ns, sensitivity, shake != 0, gravity != 0, cooldown);
    }
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_resetMotion(_: Env, _: Object, h: i64) {
    if let Some(scene) = lookup(h)
        && let Ok(mut s) = scene.lock()
    {
        s.motion.reset();
        s.pet.set_device_slide(vec2(0.,0.));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_frame(
    env: Env,
    _: Object,
    h: i64,
    seconds: f32,
    dx: f32,
    dy: f32,
    flags: i32,
    scroll: f32,
    speed: f32,
    nap: f32,
    trick: i32,
    scale: i32,
    outline: i32,
    argb: Object,
    info: Object,
    audio: Object,
) -> i32 {
    let Some(scene) = lookup(h) else {
        return -1;
    };
    let Ok(mut s) = scene.lock() else {
        return -1;
    };
    let (data, samples) = s.step(
        seconds,
        dx,
        dy,
        flags,
        scroll,
        speed,
        nap,
        trick,
        scale,
        outline,
        !audio.is_null(),
    );
    unsafe {
        if !write_array(env, info, &data, 213) && !write_array(env, info, &data[..12], 213) {
            return -1;
        }
        if data[7] == 0. && !write_array(env, argb, &s.canvas.pixels, 211) {
            return -1;
        }
        if !samples.is_empty() && write_array(env, audio, &samples, 210) {
            return samples.len() as i32;
        }
    }
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_coatPalette(
    _: Env, _: Object, species: i32, coat: i32,
) -> i64 {
    let Some(species) = Species::ALL.get(species as usize) else { return -1; };
    if species.id() == "pig" { return -1; }
    let blueprint = species.blueprint();
    let Some(coat) = blueprint.coats.get(coat as usize) else { return -1; };
    (((coat.fur & 0xffffff) as i64) << 24) | ((coat.dark & 0xffffff) as i64)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_catalog(env: Env, _: Object) -> Object {
    let Ok(json) = CString::new(catalog::catalog()) else {
        return std::ptr::null_mut();
    };
    unsafe {
        let new: unsafe extern "system" fn(Env, *const c_char) -> Object =
            std::mem::transmute(slot(env, 167));
        new(env, json.as_ptr())
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_wh0ba_pitterpat_1android_Engine_cursor(
    env: Env,
    _: Object,
    shape: i32,
    colour: i32,
    side: i32,
    argb: Object,
) -> i32 {
    if !(1..=512).contains(&side) {
        return -1;
    }
    let Some(&shape) = Shape::ALL.get(shape as usize) else {
        return -1;
    };
    let Some(&colour) = Colour::ALL.get(colour as usize) else {
        return -1;
    };
    let mut art = Cursor { shape, colour }.art(side as usize);
    for p in &mut art.pixels {
        *p = straight(*p);
    }
    if !unsafe { write_array(env, argb, &art.pixels, 211) } {
        return -1;
    }
    (art.hot.0 << 16 | art.hot.1) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::moves::Mood;

    fn frame(s:&mut Scene, flags:i32) -> [f32;14] {
        let (data,_) = s.step(1./30., 0.,0.,flags,0.,1.,25.,-1,48,0,false);
        assert!(data.iter().all(|n|n.is_finite()));
        assert!(s.pet.pose().is_finite());
        if data[7]==0. { assert!(s.canvas.pixels.len()<=600*564); }
        data
    }

    #[test]
    fn shake_sensor_drives_real_engine_animations_and_recovers() {
        let id=Species::ALL.iter().position(|s|s.id()=="cat").unwrap_or(0) as i32;
        let mut s=Scene::new(id,0,0,5).unwrap();
        s.pet.start(Mood::Nap);
        let t=1_000_000_000;
        assert_eq!(s.motion.sample([0.,0.,9.81],t,1.,true,false,2.),0);
        assert_eq!(s.motion.sample([5.5,0.,9.81],t+20_000_000,1.,true,false,2.),1);
        frame(&mut s,0);
        assert_eq!(s.pet.mood(),Some(Mood::Wake));
        assert_eq!(s.motion.sample([-6.,0.,9.81],t+210_000_000,1.,true,false,2.),2);
        frame(&mut s,0);
        assert_eq!(s.pet.mood(),Some(Mood::Fall));
        let before=s.pet.pose().position.z;
        for _ in 0..5 { frame(&mut s,0); }
        assert!(s.pet.pose().position.z>before+0.1);
        assert_eq!(s.motion.sample([13.,0.,9.81],t+400_000_000,1.,true,false,2.),3);
        frame(&mut s,0);
        assert_eq!(s.pet.mood(),Some(Mood::Dizzy));
        assert!(s.pet.has_puffs());
        assert_eq!(s.motion.sample([-15.,0.,9.81],t+600_000_000,1.,true,false,2.),4);
        frame(&mut s,0);
        assert_eq!(s.pet.mood(),Some(Mood::Tumble));
        for _ in 0..150 { frame(&mut s,0); }
        assert!(!matches!(s.pet.mood(),Some(Mood::Dizzy|Mood::Tumble|Mood::Fall)));
    }

    #[test]
    fn tilt_moves_real_scene_even_with_stale_pointer_and_stops_on_reset() {
        let mut s=Scene::new(0,0,0,3).unwrap();
        s.pet.start(Mood::Nap);
        let mut distance=0.0;
        for i in 0..24 {
            s.motion.sample([-9.,0.,4.],1_000_000_000+i*33_333_333,1.,false,true,2.);
            distance += frame(&mut s,1)[0];
        }
        assert!(distance>0.30,"downhill travel {distance}");
        s.motion.reset();
        let mut further=0.0;
        for _ in 0..24 { further+=frame(&mut s,0)[0]; }
        assert!(further.abs()<0.15,"travel after reset {further}");
    }

    #[test]
    fn each_species_can_animate_device_shake_without_invalid_pose() {
        for species in Species::ALL {
            if species.id()=="pig" { continue; }
            let mut pet=Pet::with_grain(species,0,Accessory::None,7,0.06);
            for level in 1..=4 {
                assert!(pet.device_shake(level,vec2(1.,0.)));
                for _ in 0..30 {
                    let travel=pet.update(1./30.,Input::default());
                    assert!(travel.is_finite() && pet.pose().is_finite(),"{} level {level}",species.id());
                }
            }
        }
    }
}
