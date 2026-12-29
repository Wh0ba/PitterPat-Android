use super::sea::*;
use super::*;
use crate::swim::ARMS;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Jet,
    speed: 3.0,
    push: 8.0,
    turn: 4.6,
    beat: 1.25,
    reach: 0.90,
    prone: 0.62,
    fins: 0.0,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.0, 0.0, 0.545), vec3(0.225, 0.230, 0.215)],
        thorax: [vec3(0.0, 0.0, 0.400), vec3(0.135, 0.145, 0.110)],
        belly: [vec3(0.0, 0.0, 0.345), vec3(0.130, 0.140, 0.090)],
        rump: [vec3(0.0, 0.0, 0.315), vec3(0.115, 0.125, 0.075)],
        throat: 0.130,
        tail: [vec3(0.0, 0.0, 0.310), vec3(0.0, 0.0, 0.290)],
        curl: vec2(0.0, 0.0),
        wing: None,
    }
    .frame();
    let mut p = f.trunk();
    let arms = arms(0.105, 0.300, 0.330, [0.95, 1.25, 1.60]);
    clothe(&arms, [0.068, 0.056, 0.044, 0.032], 0.045, Paint::Fur, &mut p);
    let b = f.finish(
        p,
        Nature {
            face: fish_face(33.0, -10.0, -28.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.4, wag: 0.0, floppy: 0.0 },
            voice_hz: 480.0,
        },
    );
    Blueprint { arms, ..b }.swimming(SWIM)
}

pub fn arms(wide: f32, high: f32, long: f32, out: [f32; 3]) -> Vec<Arm> {
    let place = |i: usize| {
        let (s, c) = ((i as f32 + 0.5) * TAU / ARMS as f32).sin_cos();
        Arm::radial(vec3(wide * c, wide * s, high), long, out)
    };
    (0..ARMS).map(place).collect()
}

pub fn clothe(arms: &[Arm], r: [f32; 4], k: f32, paint: Paint, p: &mut Vec<Part>) {
    for (i, arm) in arms.iter().enumerate() {
        for j in 0..3 {
            p.push(cone(TAIL + i * 3 + j, [arm.at[j], arm.at[j + 1]], [r[j], r[j + 1]], paint, k));
        }
    }
}

const COATS: &[Coat] = &[
    coat("coral", [0xF5A59A, 0xFFE3DA, 0xD07C78, 0xFBC9BC], Pattern::Rings),
    coat("lilac", [0xC6B2E8, 0xF3EAFF, 0x9A84C4, 0xE0D0F8], Pattern::Rings),
    coat("blue ringed", [0xF3DDA6, 0xFFF7DF, 0xC2A46E, 0x79A9E6], Pattern::Rings),
    coat("mint", [0xA4DCC4, 0xE9FAF0, 0x74AE98, 0xC8F0DC], Pattern::Rings),
];

const WAVE: Mood = Mood::Trick(0);
const HAT: Mood = Mood::Trick(1);
const DANCE: Mood = Mood::Trick(2);
const SQUIRT: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Octopus",
    ground: "#f3b6a8",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Anemone, wide: 0.36 },
    moves: &[
        Move::new(WAVE, "Wave an arm", 2.6).heard(Sound::Greet).seen(0.4),
        Move::new(HAT, "Wear a shell as a hat", 4.2).heard(Sound::Happy).seen(0.5),
        Move::new(DANCE, "Dance with all eight arms", 3.6).heard(Sound::Happy).seen(0.3),
        Move::new(SQUIRT, "Squirt and shoot up", 2.2).heard(Sound::Play).seen(0.6),
        Move::new(Mood::Play, "Cartwheel", 2.4).heard(Sound::Play).seen(0.1),
        Move::new(Mood::Nap, "Melt into a puddle", f32::INFINITY).seen(0.4),
        Move::new(Mood::Happy, "Curl every arm", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.head_roll = 0.14 * wave(t, 0.21);
            p.open = 0.06 * wave(t, 0.27);
            p.coil = 0.10 * sometimes(t, 0.14, 0.2);
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 1.6);
            p.settle = down;
            p.stretch = 1.0 - 0.14 * down;
            p.open = 0.42 * down;
            p.coil = -0.10 * down;
            p.head_roll = 0.16 * down;
        }
        WAVE => {
            let up = hold(t, [0.1, 0.5, 2.0, 2.5]);
            p.raise = [(1.35 + 0.35 * wave(t, 2.0)) * up, 0.0];
            p.roll = -0.14 * up;
            p.head_roll = -0.12 * up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.2;
        }
        HAT => {
            let on = hold(t, [0.3, 0.6, 3.5, 3.9]);
            let hands = hold(t, [0.0, 0.4, 0.9, 1.3]);
            p.prop = on;
            p.raise = [1.7 * hands; 2];
            p.head_roll = 0.20 * wave(t, 0.8) * on;
            p.lift = 0.03 * wave(t, 1.6).abs() * on;
            p.stretch = 1.0 - 0.05 * bump(t, 0.5, 0.9);
            a.eyes = if t > 1.2 && on > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        DANCE => {
            let go = hold(t, [0.1, 0.5, 3.0, 3.5]);
            let beat = wave(t, 1.5);
            p.roll = 0.20 * beat * go;
            p.head_roll = -0.22 * beat * go;
            p.raise = [(0.7 + 0.7 * beat) * go, (0.7 - 0.7 * beat) * go];
            p.open = 0.20 * wave(t, 3.0) * go;
            p.coil = 0.25 * wave(t - 0.1, 3.0) * go;
            p.lift = 0.06 * wave(t, 1.5).abs() * go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        SQUIRT => {
            let ready = hold(t, [0.1, 0.4, 0.5, 0.6]);
            let shot = bump(t, 0.50, 1.80);
            p.stretch = 1.0 - 0.12 * ready + 0.12 * bump(t, 0.5, 1.0);
            p.open = 0.45 * ready - 0.60 * bump(t, 0.5, 1.2) + 0.5 * bump(t, 1.1, 1.9);
            p.lift = 0.48 * shot;
            p.look = 1.0 - shot;
            a.scatter = (0.50..0.85).contains(&t).then_some(Glyph::Bubble);
            a.snap = 3.2;
        }
        Mood::Play => {
            let go = bump(t, 0.1, 2.2);
            p.roll = over(t, 0.3, 1.9);
            p.lift = 0.16 * go;
            p.open = 0.55 * hold(t, [0.1, 0.4, 1.8, 2.2]);
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.9, 2.2]);
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
        Mood::Hide => {
            slip_in(c, a, 1.2);
            a.posture.open = -0.5 * ramp(t, 0.5, 1.0);
            a.posture.stretch = 1.0 + 0.10 * ramp(t, 0.6, 1.0);
        }
        Mood::Emerge => {
            rise(c, a, 0.8);
            a.posture.pitch = 0.0;
            a.posture.open = 0.45 * bump(t, 1.2, 1.9);
        }
        _ => {
            let beat = wave(t, 1.8);
            p.coil = 0.45 + 0.30 * beat;
            p.open = 0.25;
            p.raise = [0.8; 2];
            p.lift = 0.05 * beat.abs();
            p.stretch = 1.0 + 0.04 * beat;
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
    }
}
