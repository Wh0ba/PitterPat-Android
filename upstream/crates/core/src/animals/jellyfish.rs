use super::sea::*;
use super::*;
use glam::{vec2, vec3};

use super::octopus::{arms, clothe};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Jet,
    speed: 2.4,
    push: 8.0,
    turn: 5.4,
    beat: 1.1,
    reach: 1.15,
    prone: 0.50,
    fins: 0.0,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.0, 0.0, 0.560), vec3(0.245, 0.245, 0.190)],
        thorax: [vec3(0.0, 0.0, 0.480), vec3(0.150, 0.150, 0.080)],
        belly: [vec3(0.0, 0.0, 0.450), vec3(0.130, 0.130, 0.075)],
        rump: [vec3(0.0, 0.0, 0.420), vec3(0.110, 0.110, 0.070)],
        throat: 0.150,
        tail: [vec3(0.0, 0.0, 0.410), vec3(0.0, 0.0, 0.390)],
        curl: vec2(0.0, 0.0),
        wing: None,
    }
    .frame();
    let mut p = f.trunk();
    let arms = arms(0.090, 0.420, 0.310, [0.22, 0.10, 0.18]);
    clothe(&arms, [0.044, 0.036, 0.032, 0.024], 0.012, Paint::Fur, &mut p);
    for i in 0..8 {
        let (s, k) = (i as f32 * TAU / 8.0).sin_cos();
        p.push(ball(HEAD, vec3(0.185 * k, 0.185 * s, 0.470), vec3(0.072, 0.072, 0.052), Paint::Light, 0.03));
    }
    let b = f.finish(
        p,
        Nature {
            face: fish_face(30.0, -2.0, -17.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.6, wag: 0.0, floppy: 0.0 },
            voice_hz: 760.0,
        },
    );
    Blueprint { arms, ..b }.swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("moon", [0xC3D4F6, 0xF4F7FF, 0x93A5D6, 0xF3B9DC], Pattern::Clover),
    coat("peach", [0xFBC7AE, 0xFFF0E4, 0xD8977F, 0xFFF3D0], Pattern::Clover),
    coat("grape", [0xCDB4EC, 0xF7EFFF, 0xA084CB, 0xFFD6EA], Pattern::Clover),
];

const BOUNCE: Mood = Mood::Trick(0);
const TWIRL: Mood = Mood::Trick(1);
const BOW: Mood = Mood::Trick(2);
const FLOAT: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Jellyfish",
    ground: "#b9b6ec",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Pond, wide: 0.34 },
    moves: &[
        Move::new(BOUNCE, "Bounce up and down", 3.2).heard(Sound::Happy).seen(0.4),
        Move::new(TWIRL, "Twirl its skirt", 3.0).heard(Sound::Happy).seen(0.3),
        Move::new(BOW, "Take a bow", 2.6).heard(Sound::Greet).seen(0.4),
        Move::new(FLOAT, "Float away and back", 4.0).seen(0.6),
        Move::new(Mood::Play, "Turn head over heels", 2.6).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Settle like a mushroom", f32::INFINITY).seen(0.4),
        Move::new(Mood::Happy, "Shimmy", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.roll = 0.07 * wave(t, 0.15);
            p.lift = 0.03 * wave(t, 0.25);
            p.open = 0.05 * wave(t, 0.25);
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 2.0);
            p.settle = 0.8 * down;
            p.open = 0.95 * down;
            p.coil = 0.10 * down;
            p.stretch = 1.0 - 0.08 * down;
        }
        BOUNCE => {
            let go = hold(t, [0.1, 0.4, 2.6, 3.1]);
            let beat = wave(t, 1.25);
            p.lift = (0.14 + 0.14 * beat) * go;
            p.stretch = 1.0 + 0.09 * wave(t + 0.12, 1.25) * go;
            p.open = -0.30 * wave(t + 0.10, 1.25) * go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        TWIRL => {
            let go = hold(t, [0.1, 0.7, 2.2, 2.9]);
            p.yaw = 2.0 * over(t, 0.2, 2.7);
            p.open = 0.70 * go;
            p.lift = 0.10 * go;
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        BOW => {
            let bow = hold(t, [0.2, 0.8, 1.6, 2.3]);
            p.pitch = 0.60 * bow;
            p.head_pitch = 0.30 * bow;
            p.raise = [0.9 * bow; 2];
            p.look = 1.0 - bow;
            a.eyes = if bow > 0.6 { Eyes::Asleep } else { Eyes::Open };
        }
        FLOAT => {
            let up = hold(t, [0.1, 1.6, 2.2, 3.9]);
            p.lift = 0.46 * up;
            p.roll = 0.20 * wave(t, 0.5) * up;
            p.open = 0.25 * up;
            p.coil = 0.12 * wave(t, 0.8) * up;
            a.eyes = if up > 0.8 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Play => {
            p.pitch = over(t, 0.3, 2.1);
            p.lift = 0.34 * bump(t, 0.1, 2.4);
            p.open = 0.35 * bump(t, 0.2, 2.3);
            p.look = 1.0 - hold(t, [0.1, 0.3, 2.0, 2.4]);
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
        Mood::Hide => {
            slip_in(c, a, -0.8);
            a.posture.open = 0.5 * bump(t, 0.5, 1.5);
        }
        Mood::Emerge => {
            rise(c, a, -1.0);
            a.posture.pitch = 0.0;
        }
        _ => {
            let beat = wave(t, 2.0);
            p.roll = 0.15 * beat;
            p.head_roll = -0.12 * beat;
            p.open = 0.25 + 0.15 * wave(t, 4.0);
            p.coil = 0.20 * beat;
            p.lift = 0.05 * beat.abs();
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
