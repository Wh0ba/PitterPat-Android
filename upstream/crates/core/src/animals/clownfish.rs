use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 3.3,
    push: 8.5,
    turn: 6.5,
    beat: 2.6,
    reach: 0.50,
    prone: 0.0,
    fins: 0.5,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.120, 0.0, 0.400), vec3(0.200, 0.170, 0.185)],
        thorax: [vec3(0.000, 0.0, 0.400), vec3(0.190, 0.155, 0.185)],
        belly: [vec3(-0.110, 0.0, 0.400), vec3(0.160, 0.115, 0.155)],
        rump: [vec3(-0.205, 0.0, 0.400), vec3(0.105, 0.075, 0.105)],
        throat: 0.155,
        tail: [vec3(-0.265, 0.0, 0.400), vec3(-0.440, 0.0, 0.400)],
        curl: vec2(0.0, 0.0),
        wing: Some(Wing {
            root: vec3(0.040, 0.130, 0.365),
            bones: [0.055, 0.055, 0.045],
            folded: [vec3(-0.85, 0.60, -0.10); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    f.tail_parts([0.072, 0.080, 0.088, 0.094, 0.092, 0.078], [Paint::Fur; 5], 0.40, &mut p);
    blade(&mut p, THORAX, [vec3(0.010, 0.0, 0.560), vec3(-0.085, 0.0, 0.600)], [0.055, 0.048], Paint::Fur);
    blade(&mut p, LUMBAR, [vec3(-0.120, 0.0, 0.535), vec3(-0.200, 0.0, 0.550)], [0.050, 0.042], Paint::Fur);
    blade(&mut p, LUMBAR, [vec3(-0.110, 0.0, 0.265), vec3(-0.180, 0.0, 0.245)], [0.048, 0.038], Paint::Fur);
    wings(&f, [0.050, 0.062, 0.066, 0.050], 0.36, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(44.0, 8.0, -14.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.3, wag: 0.6, floppy: 0.0 },
            voice_hz: 860.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("orange", [0xFFAE7A, 0xFFFFFF, 0x6E5A72, 0xFFD2A8], Pattern::Clown),
    coat("maroon", [0xD98A93, 0xFFF9EE, 0x7A4F66, 0xF3BFC0], Pattern::Clown),
    coat("midnight", [0x7D7698, 0xFFFFFF, 0x5B5476, 0xB8B1D2], Pattern::Clown),
];

const PEEK: Mood = Mood::Trick(0);
const FAN: Mood = Mood::Trick(1);
const CHATTER: Mood = Mood::Trick(2);
const TWIRL: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Clownfish",
    ground: "#7fcbd6",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Anemone, wide: 0.34 },
    moves: &[
        Move::new(PEEK, "Look both ways", 3.0).seen(0.5),
        Move::new(FAN, "Fan its eggs", 3.4).seen(1.1),
        Move::new(CHATTER, "Chatter its teeth", 2.0).heard(Sound::Call).seen(0.4),
        Move::new(TWIRL, "Chase its tail", 2.4).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Play, "Dart about", 2.2).heard(Sound::Play).seen(1.2),
        Move::new(Mood::Nap, "Snuggle down", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Waggle", 2.8).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.9, 0.35);
            p.lift = 0.025 * wave(t, 0.45);
            flap(p, 0.3, 0.2 * wave(t, 1.4));
        }
        Mood::Nap => {
            lie_down(p, t, -0.30);
            p.bend_yaw = 0.25 * ramp(t, 0.0, 1.4);
        }
        PEEK => {
            let go = hold(t, [0.1, 0.3, 2.5, 2.9]);
            let side = ramp(t, 0.3, 0.6) - 2.0 * ramp(t, 1.2, 1.6) + ramp(t, 2.3, 2.7);
            p.yaw = 0.65 * side;
            p.head_yaw = 0.35 * side;
            p.lift = 0.05 * go;
            p.look = 1.0 - go;
            p.pitch = -0.10 * go;
            flap(p, go, 0.4 * wave(t, 2.6) * go);
            a.snap = 2.8;
        }
        FAN => {
            let go = hold(t, [0.2, 0.6, 2.8, 3.3]);
            p.pitch = 0.42 * go;
            p.lift = -0.04 * go;
            p.look = 1.0 - go;
            flap(p, go, 0.55 * wave(t, 3.4) * go);
            p.tail_sway = 0.14 * wave(t, 3.4) * go;
            p.mouth = 0.3 * sometimes(t, 0.8, 0.3) * go;
            a.snap = 2.6;
        }
        CHATTER => {
            let go = hold(t, [0.05, 0.2, 1.5, 1.9]);
            p.mouth = (0.40 + 0.40 * wave(t, 6.5)) * go;
            p.head_pitch = -0.12 * go;
            p.pitch = -0.14 * go;
            p.lift = 0.03 * go;
            flap(p, go, 0.15 * go);
            a.snap = 3.2;
        }
        TWIRL => {
            let go = hold(t, [0.1, 0.3, 1.9, 2.3]);
            p.yaw = 2.0 * over(t, 0.1, 2.1);
            p.bend_yaw = 0.60 * go;
            p.tail_sway = -0.16 * go;
            p.roll = -0.20 * go;
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        Mood::Play => {
            let go = hold(t, [0.05, 0.2, 1.8, 2.1]);
            p.yaw = 0.8 * wave(t, 1.0) * go;
            p.roll = -0.30 * wave(t, 1.0) * go;
            p.lift = 0.16 * wave(t + 0.1, 1.6).abs() * go;
            p.tail_sway = 0.22 * wave(t, 3.4) * go;
            p.look = 1.0 - go;
            a.drift = 1.3 * wave(t, 0.5).max(0.0) * go;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
        Mood::Hide => {
            slip_in(c, a, 0.0);
            a.posture.pitch = 0.9 * ramp(t, 0.6, 1.0);
        }
        Mood::Emerge => rise(c, a, 0.0),
        _ => {
            wiggle(p, t, 2.2, 1.1);
            p.yaw = 0.22 * wave(t, 1.1);
            p.lift = 0.05 * wave(t, 1.1).abs();
            flap(p, 0.9, 0.35 * wave(t, 2.2));
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
