use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 3.9,
    push: 7.0,
    turn: 4.6,
    beat: 2.0,
    reach: 0.46,
    prone: 0.0,
    fins: 0.95,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.170, 0.0, 0.400), vec3(0.205, 0.195, 0.185)],
        thorax: [vec3(0.020, 0.0, 0.400), vec3(0.190, 0.175, 0.180)],
        belly: [vec3(-0.110, 0.0, 0.405), vec3(0.170, 0.135, 0.145)],
        rump: [vec3(-0.225, 0.0, 0.415), vec3(0.125, 0.088, 0.098)],
        throat: 0.160,
        tail: [vec3(-0.300, 0.0, 0.420), vec3(-0.530, 0.0, 0.440)],
        curl: vec2(0.02, 0.02),
        wing: Some(Wing {
            root: vec3(0.045, 0.125, 0.330),
            bones: [0.080, 0.080, 0.070],
            folded: [vec3(-0.55, 1.0, -0.45); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(cone(HEAD, [vec3(0.250, 0.0, 0.420), vec3(0.415, 0.0, 0.410)], [0.115, 0.048], Paint::Fur, 0.07));
    f.tail_parts([0.074, 0.062, 0.052, 0.044, 0.040, 0.036], [Paint::Fur; 5], 0.8, &mut p);
    blade(&mut p, THORAX, [vec3(-0.030, 0.0, 0.550), vec3(-0.115, 0.0, 0.725)], [0.110, 0.038], Paint::Fur);
    blade(&mut p, TAIL + 4, [vec3(-0.500, 0.0, 0.455), vec3(-0.605, 0.0, 0.605)], [0.070, 0.036], Paint::Fur);
    blade(&mut p, TAIL + 4, [vec3(-0.500, 0.0, 0.425), vec3(-0.575, 0.0, 0.310)], [0.060, 0.032], Paint::Fur);
    wings(&f, [0.070, 0.062, 0.048, 0.028], 0.34, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { mouth: Mouth::Grin, ..fish_face(47.0, 8.0, -20.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.3, wag: 0.4, floppy: 0.0 },
            voice_hz: 210.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("great white", [0xA9B8CB, 0xFFFFFF, 0x7E90A8, 0xF7C9C0], Pattern::Gills),
    coat("blue", [0x8DB4E6, 0xFDFEFF, 0x6690C8, 0xF7C9C0], Pattern::Gills),
    coat("lemon", [0xEBD999, 0xFFFCEC, 0xC7AE70, 0xF7C9C0], Pattern::Gills),
    coat("rose", [0xF2B3C2, 0xFFF8F8, 0xCB8499, 0xF7C9C0], Pattern::Gills),
];

const SMILE: Mood = Mood::Trick(0);
const CIRCLE: Mood = Mood::Trick(1);
const PEEK: Mood = Mood::Trick(2);
const BOOP: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Shark",
    ground: "#8cc4e6",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Pond, wide: 0.40 },
    moves: &[
        Move::new(SMILE, "Show its smile", 2.6).heard(Sound::Greet).seen(0.3),
        Move::new(CIRCLE, "Circle round", 3.0).seen(1.0),
        Move::new(PEEK, "Peek over the waves", 3.4).seen(0.6),
        Move::new(BOOP, "Ask for a boop", 3.0).heard(Sound::Happy).seen(0.3),
        Move::new(Mood::Play, "Leap out of the water", 1.9).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Nap, "Rest on the bottom", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Wag its whole body", 2.8).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.roll = 0.07 * wave(t, 0.22);
            p.bend_yaw = 0.10 * wave(t, 0.30);
            p.head_roll = 0.16 * sometimes(t, 0.13, 0.6);
        }
        Mood::Nap => {
            lie_down(p, t, -0.16);
            p.bend_yaw = -0.18;
        }
        SMILE => {
            let up = hold(t, [0.1, 0.5, 2.0, 2.5]);
            p.mouth = 0.95 * up;
            p.head_pitch = -0.20 * up;
            p.head_roll = 0.22 * up;
            p.stretch = 1.0 + 0.03 * up;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        CIRCLE => {
            let go = hold(t, [0.2, 0.6, 2.4, 2.8]);
            p.yaw = over(t, 0.2, 2.7);
            p.roll = -0.38 * go;
            p.bend_yaw = 0.40 * go;
            p.tail_sway = -0.10 * go;
            p.look = 1.0 - go;
            a.drift = 1.5 * go;
            a.snap = 2.0;
        }
        PEEK => {
            let up = hold(t, [0.2, 0.7, 2.6, 3.2]);
            p.pitch = -0.95 * up;
            p.head_pitch = 0.95 * up;
            p.lift = 0.20 * up;
            p.head_yaw = 0.55 * wave(t, 0.55) * up;
            p.look = 1.0 - up;
            flap(p, up, 0.3 * wave(t, 1.6) * up);
        }
        BOOP => {
            let up = hold(t, [0.1, 0.6, 2.3, 2.8]);
            p.pitch = -0.26 * up;
            p.head_pitch = -0.18 * up;
            p.reach = 0.10 * up + 0.10 * bump(t, 1.2, 1.7);
            p.bend_yaw = 0.12 * wave(t, 1.5) * up;
            p.tail_sway = 0.16 * wave(t, 1.5) * up;
            a.eyes = if t > 1.2 && up > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.drift = 0.3 * bump(t, 0.2, 1.4);
        }
        Mood::Play => {
            let air = bump(t, 0.30, 1.40);
            p.lift = 0.52 * air;
            p.pitch = -0.85 * hold(t, [0.15, 0.4, 0.75, 1.0]) + 0.70 * bump(t, 0.85, 1.55);
            p.roll = over(t, 0.45, 1.25);
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.3, 1.6]);
            flap(p, air, 0.3 * air);
            a.drift = 1.1 * bump(t, 0.3, 1.5);
            a.scatter = (0.25..0.40).contains(&t).then_some(Glyph::Bubble);
            a.eyes = if air > 0.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        Mood::Hide => dive(c, a, 0.26, -0.8),
        Mood::Emerge => rise(c, a, -0.6),
        _ => {
            wiggle(p, t, 1.7, 1.15);
            p.head_pitch = -0.12;
            flap(p, 0.7, 0.2 * wave(t, 1.7));
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
