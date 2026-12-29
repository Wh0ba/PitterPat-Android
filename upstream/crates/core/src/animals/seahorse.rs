use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Flutter,
    speed: 2.1,
    push: 3.6,
    turn: 3.4,
    beat: 4.6,
    reach: 0.34,
    prone: 0.24,
    fins: 0.45,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.060, 0.0, 0.740), vec3(0.155, 0.150, 0.145)],
        thorax: [vec3(-0.015, 0.0, 0.510), vec3(0.108, 0.105, 0.120)],
        belly: [vec3(0.005, 0.0, 0.400), vec3(0.112, 0.105, 0.115)],
        rump: [vec3(-0.015, 0.0, 0.300), vec3(0.090, 0.084, 0.090)],
        throat: 0.084,
        tail: [vec3(-0.030, 0.0, 0.235), vec3(-0.070, 0.0, -0.245)],
        curl: vec2(-0.05, -0.78),
        wing: Some(Wing {
            root: vec3(-0.060, 0.070, 0.560),
            bones: [0.050, 0.045, 0.035],
            folded: [vec3(-0.80, 0.55, 0.20); 3],
        }),
    }
    .frame();
    let mut p = f.trunk();
    p.push(cone(HEAD, [vec3(0.175, 0.0, 0.705), vec3(0.350, 0.0, 0.675)], [0.056, 0.036], Paint::Fur, 0.05));
    p.push(ball(HEAD, vec3(0.360, 0.0, 0.673), vec3(0.034, 0.048, 0.046), Paint::Fur, 0.02));
    for (x, z, r) in [(0.075, 0.895, 0.034), (0.010, 0.888, 0.036), (-0.052, 0.852, 0.034)] {
        p.push(ball(HEAD, vec3(x, 0.0, z), Vec3::splat(r), Paint::Accent, 0.030));
    }
    f.tail_parts([0.072, 0.058, 0.047, 0.038, 0.032, 0.026], [Paint::Fur; 5], 1.0, &mut p);
    blade(
        &mut p,
        LUMBAR,
        [vec3(-0.110, 0.0, 0.440), vec3(-0.200, 0.0, 0.470)],
        [0.070, 0.040],
        Paint::Accent,
    );
    wings(&f, [0.036, 0.040, 0.036, 0.024], 0.36, Paint::Accent, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { mouth: Mouth::Beak, ..fish_face(44.0, 10.0, -16.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.5, wag: 0.1, floppy: 0.0 },
            voice_hz: 1050.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("sunny", [0xFBD88C, 0xFFF6DA, 0xDDA760, 0xFBB98A], Pattern::Bands),
    coat("blossom", [0xF7B7C8, 0xFFF0F0, 0xD6869E, 0xFBD5A8], Pattern::Bands),
    coat("kelp", [0xB2D7A4, 0xF3F8DF, 0x84AC7C, 0xF3E29A], Pattern::Bands),
    coat("violet", [0xC4B5EE, 0xF5F0FF, 0x9684C8, 0xF6BFDC], Pattern::Bands),
];

const ANCHOR: Mood = Mood::Trick(0);
const CURTSY: Mood = Mood::Trick(1);
const SLURP: Mood = Mood::Trick(2);
const PIROUETTE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Seahorse",
    ground: "#8fd2c0",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Weed, wide: 0.32 },
    moves: &[
        Move::new(ANCHOR, "Sway in the current", 4.0).seen(1.0),
        Move::new(CURTSY, "Curtsy", 2.6).heard(Sound::Greet).seen(0.6),
        Move::new(SLURP, "Slurp a shrimp", 2.6).seen(1.1),
        Move::new(PIROUETTE, "Pirouette", 2.8).heard(Sound::Happy).seen(0.5),
        Move::new(Mood::Play, "Bounce on its tail", 2.4).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Hang about asleep", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Dance at dawn", 3.2).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.pitch = 0.05 * wave(t, 0.26);
            p.tail_curl = 0.10 * wave(t, 0.17);
            p.head_pitch = 0.10 * sometimes(t, 0.15, 0.3);
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 1.6);
            p.lift = -0.07 * down;
            p.head_pitch = 0.42 * down;
            p.pitch = 0.10 * down + 0.05 * wave(t, 0.2);
            p.tail_curl = -0.10 * down;
        }
        ANCHOR => {
            let on = hold(t, [0.1, 0.7, 3.3, 3.9]);
            p.lift = -0.05 * on;
            p.tail_curl = 0.35 * on;
            p.pitch = 0.24 * wave(t, 0.55) * on;
            p.roll = 0.20 * wave(t + 0.4, 0.55) * on;
            p.head_pitch = -0.16 * wave(t, 0.55) * on;
            a.eyes = if on > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        CURTSY => {
            let bow = hold(t, [0.2, 0.8, 1.5, 2.2]);
            p.pitch = 0.42 * bow;
            p.head_pitch = 0.50 * bow;
            p.lift = -0.05 * bow;
            p.tail_curl = -0.12 * bow;
            p.look = 1.0 - bow;
            flap(p, bow, 0.0);
            a.eyes = if bow > 0.6 { Eyes::Asleep } else { Eyes::Open };
        }
        SLURP => {
            let aim = hold(t, [0.1, 0.8, 1.0, 1.1]);
            let snap = bump(t, 1.05, 1.45);
            p.pitch = 0.20 * aim - 0.10 * snap;
            p.head_pitch = 0.36 * aim - 0.55 * snap;
            p.reach = 0.25 * snap;
            p.look = 1.0 - aim.max(snap);
            a.eyes = if t > 1.5 && t < 2.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        PIROUETTE => {
            let go = hold(t, [0.1, 0.5, 2.2, 2.7]);
            p.yaw = 2.0 * over(t, 0.3, 2.5);
            p.lift = 0.16 * go;
            p.stretch = 1.0 + 0.05 * go;
            p.tail_curl = 0.18 * go;
            p.look = 1.0 - go;
            flap(p, go, 0.0);
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.2;
        }
        Mood::Play => {
            let go = hold(t, [0.1, 0.3, 1.9, 2.3]);
            let up = wave(t, 1.3).abs();
            p.lift = 0.30 * up * go;
            p.tail_curl = (0.30 * up - 0.10) * go;
            p.stretch = 1.0 + (0.08 * up - 0.05) * go;
            p.head_pitch = -0.12 * go;
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
        Mood::Hide => slip_in(c, a, 0.9),
        Mood::Emerge => {
            rise(c, a, 0.6);
            a.posture.pitch *= 0.3;
        }
        _ => {
            let beat = wave(t, 1.25);
            p.roll = 0.22 * beat;
            p.head_roll = -0.20 * beat;
            p.yaw = 0.25 * wave(t, 0.62);
            p.lift = 0.06 * beat.abs();
            p.tail_curl = 0.14 * beat;
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
    }
}
