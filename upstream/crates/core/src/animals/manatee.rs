use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Pump,
    speed: 2.4,
    push: 3.0,
    turn: 2.8,
    beat: 0.95,
    reach: 0.36,
    prone: 0.0,
    fins: 0.45,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.215, 0.0, 0.390), vec3(0.165, 0.170, 0.155)],
        thorax: [vec3(0.020, 0.0, 0.390), vec3(0.220, 0.220, 0.205)],
        belly: [vec3(-0.110, 0.0, 0.390), vec3(0.215, 0.215, 0.200)],
        rump: [vec3(-0.250, 0.0, 0.395), vec3(0.150, 0.140, 0.125)],
        throat: 0.160,
        tail: [vec3(-0.330, 0.0, 0.395), vec3(-0.580, 0.0, 0.375)],
        curl: vec2(-0.05, 0.03),
        wing: Some(Wing {
            root: vec3(0.080, 0.165, 0.300),
            bones: [0.070, 0.065, 0.050],
            folded: [vec3(0.05, 0.55, -1.0), vec3(0.15, 0.25, -1.0), vec3(0.25, 0.05, -1.0)],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(ball(HEAD, vec3(0.330, 0.0, 0.345), vec3(0.092, 0.125, 0.090), Paint::Fur, 0.07));
    f.tail_parts([0.096, 0.080, 0.070, 0.060, 0.050, 0.040], [Paint::Fur; 5], 1.0, &mut p);
    p.push(ball(TAIL + 3, vec3(-0.560, 0.0, 0.378), vec3(0.120, 0.135, 0.036), Paint::Fur, 0.05));
    wings(&f, [0.056, 0.056, 0.054, 0.044], 0.50, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { nose_el: -6.0, nose_size: vec3(0.0, 0.034, 0.013), ..fish_face(40.0, 16.0, -24.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.9, wag: 0.2, floppy: 0.0 },
            voice_hz: 420.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("river", [0xB9B7C4, 0xEFEDF2, 0x918E9F, 0xF7C9C0], Pattern::Underside),
    coat("mossy", [0xB4C2A8, 0xF0F3E6, 0x8A9A80, 0xF7C9C0], Pattern::Underside),
    coat("sandy", [0xD8C3B0, 0xF9F0E6, 0xAE9583, 0xF7C9C0], Pattern::Underside),
];

const SNACK: Mood = Mood::Trick(0);
const BELLY: Mood = Mood::Trick(1);
const STAND_UP: Mood = Mood::Trick(2);
const KISS: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Manatee",
    ground: "#8fcfc9",
    grip: Grip::Belly,
    den: Den { kind: Kind::Weed, wide: 0.44 },
    moves: &[
        Move::new(SNACK, "Munch some lettuce", 4.6).heard(Sound::Happy).seen(0.6),
        Move::new(BELLY, "Roll over for a scratch", 4.2).heard(Sound::Happy).seen(0.8),
        Move::new(STAND_UP, "Stand on its tail", 3.8).seen(0.5),
        Move::new(KISS, "Give a kiss", 2.8).heard(Sound::Greet).seen(0.3),
        Move::new(Mood::Play, "Do a slow somersault", 3.2).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Nap, "Nap on the bottom", f32::INFINITY).seen(0.7),
        Move::new(Mood::Happy, "Clap its flippers", 3.0).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.pitch = 0.05 * wave(t, 0.13);
            p.wings = [0.10 * wave(t, 0.3), 0.10 * wave(t + 0.8, 0.3)];
            p.head_pitch = 0.10 * sometimes(t, 0.12, 0.3);
        }
        Mood::Nap => {
            lie_down(p, t, 0.06);
            p.head_pitch = 0.24 * ramp(t, 0.0, 1.4);
            p.wings = [0.25 * ramp(t, 0.0, 1.4); 2];
        }
        SNACK => {
            let up = hold(t, [0.1, 0.6, 3.8, 4.4]);
            p.prop = hold(t, [0.2, 0.5, 3.6, 4.0]);
            p.pitch = -0.30 * up;
            p.head_pitch = (0.12 + 0.07 * wave(t, 2.4)) * up;
            p.mouth = 0.35 * wave(t, 2.4).max(0.0) * up;
            p.wings = [(-0.35 + 0.10 * wave(t, 2.4)) * up; 2];
            p.look = 1.0 - up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        BELLY => {
            let up = hold(t, [0.2, 1.3, 3.2, 4.0]);
            p.roll = PI * up;
            p.head_pitch = 0.18 * up;
            p.look = 1.0 - up;
            p.wings = [(0.20 + 0.30 * wave(t, 1.6)) * up, (0.20 - 0.30 * wave(t, 1.6)) * up];
            p.spread = [0.5 * up; 2];
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        STAND_UP => {
            let up = hold(t, [0.2, 1.0, 2.9, 3.6]);
            p.pitch = -1.15 * up;
            p.head_pitch = 1.0 * up;
            p.lift = 0.05 * up;
            p.tail_pitch = -0.30 * up;
            p.head_yaw = 0.40 * wave(t, 0.45) * up;
            p.wings = [-0.25 * up; 2];
            p.look = 1.0 - up;
        }
        KISS => {
            let up = hold(t, [0.1, 0.7, 2.0, 2.6]);
            p.pitch = -0.22 * up;
            p.head_pitch = -0.22 * up;
            p.reach = 0.12 * up + 0.16 * bump(t, 0.9, 1.6);
            p.mouth = 0.4 * bump(t, 0.9, 1.6);
            p.wings = [-0.30 * up; 2];
            a.drift = 0.25 * bump(t, 0.2, 1.5);
            a.eyes = if up > 0.5 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Play => {
            p.pitch = over(t, 0.3, 2.7);
            p.lift = 0.30 * bump(t, 0.1, 3.0);
            p.bend_pitch = 0.35 * bump(t, 0.2, 2.8);
            p.look = 1.0 - hold(t, [0.1, 0.5, 2.6, 3.0]);
            flap(p, 0.8 * bump(t, 0.2, 2.8), 0.0);
            a.eyes = Eyes::Happy;
            a.snap = 1.8;
        }
        Mood::Hide => slip_in(c, a, 0.5),
        Mood::Emerge => rise(c, a, 0.3),
        _ => {
            let clap = wave(t, 1.7);
            p.pitch = -0.55;
            p.head_pitch = 0.32 + 0.05 * clap;
            p.wings = [-0.30 + 0.35 * clap; 2];
            p.lift = 0.03 * clap.abs();
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
