use super::octopus::clothe;
use super::sea::*;
use super::*;
use crate::swim::ARMS;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Jet,
    speed: 3.3,
    push: 9.0,
    turn: 4.8,
    beat: 1.35,
    reach: 0.85,
    prone: 0.95,
    fins: 0.0,
};

const FEEDERS: [usize; 2] = [1, 6];

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.0, 0.0, 0.580), vec3(0.200, 0.205, 0.245)],
        thorax: [vec3(0.0, 0.0, 0.390), vec3(0.140, 0.150, 0.100)],
        belly: [vec3(0.0, 0.0, 0.350), vec3(0.125, 0.135, 0.080)],
        rump: [vec3(0.0, 0.0, 0.325), vec3(0.110, 0.120, 0.070)],
        throat: 0.135,
        tail: [vec3(0.0, 0.0, 0.315), vec3(0.0, 0.0, 0.295)],
        curl: vec2(0.0, 0.0),
        wing: None,
    }
    .frame();
    let mut p = f.trunk();
    p.push(ball(HEAD, vec3(-0.015, 0.0, 0.795), vec3(0.075, 0.080, 0.075), Paint::Fur, 0.09));
    let arms: Vec<Arm> = (0..ARMS).map(arm).collect();
    clothe(&arms, [0.058, 0.048, 0.040, 0.030], 0.034, Paint::Fur, &mut p);
    for i in FEEDERS {
        let [.., wrist, tip] = arms[i].at;
        let palm = tip + (tip - wrist) * 0.15;
        p.push(ball(TAIL + i * 3 + 2, palm, vec3(0.048, 0.048, 0.062), Paint::Accent, 0.025));
    }
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        let ends = [vec3(-0.02, 0.100 * s, 0.725), vec3(-0.03, 0.275 * s, 0.665)];
        fin(bone, ends, [0.098, 0.036], Vec3::X, 0.42, Paint::Accent, 0.035)
    });
    let b = f.finish(
        p,
        Nature {
            face: fish_face(33.0, -9.0, -27.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.3, wag: 0.0, floppy: 0.3 },
            voice_hz: 620.0,
        },
    );
    Blueprint { arms, ear: vec3(-0.02, 0.120, 0.715), ..b }.swimming(SWIM)
}

fn arm(i: usize) -> Arm {
    let (s, c) = ((i as f32 + 0.5) * TAU / ARMS as f32).sin_cos();
    let root = vec3(0.092 * c, 0.092 * s, 0.310);
    if FEEDERS.contains(&i) {
        Arm::radial(root, 0.390, [0.95, 1.25, 1.95])
    } else {
        Arm::radial(root, 0.240, [0.50, 0.35, 0.65])
    }
}

const COATS: &[Coat] = &[
    coat("rose", [0xF7B9BE, 0xFFEDEA, 0xD0828F, 0xF08FA0], Pattern::Mantle),
    coat("glow", [0xB4C6F2, 0xF1F5FF, 0x7F91CC, 0x8FE0DC], Pattern::Mantle),
    coat("amber", [0xF8CFA0, 0xFFF3DF, 0xCF9560, 0xF2A477], Pattern::Mantle),
    coat("plum", [0xC3A9DC, 0xF4EBFF, 0x8E6FB0, 0xA585CC], Pattern::Mantle),
];

const INK: Mood = Mood::Trick(0);
const REACH: Mood = Mood::Trick(1);
const FLAP: Mood = Mood::Trick(2);
const ROCKET: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Squid",
    ground: "#f6b7bf",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Pond, wide: 0.34 },
    moves: &[
        Move::new(INK, "Squirt some ink", 2.8).heard(Sound::Play).seen(0.4),
        Move::new(REACH, "Reach out for a hug", 3.2).heard(Sound::Greet).seen(0.4),
        Move::new(FLAP, "Flap its fins", 3.0).heard(Sound::Happy).seen(0.3),
        Move::new(ROCKET, "Take off like a rocket", 3.0).heard(Sound::Play).seen(0.5),
        Move::new(Mood::Play, "Turn a somersault", 2.6).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Flop on its arms", f32::INFINITY).seen(0.4),
        Move::new(Mood::Happy, "Wiggle every arm", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn flap(p: &mut Posture, much: f32) {
    p.ear_spread = [much, -much];
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            flap(p, 0.22 * wave(t, 0.6));
            p.roll = 0.05 * wave(t, 0.17);
            p.open = 0.06 * wave(t, 0.27);
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 1.8);
            flap(p, -0.45 * down);
            p.settle = down;
            p.roll = 0.22 * down;
            p.head_roll = 0.16 * down;
            p.open = 0.40 * down;
            p.stretch = 1.0 - 0.10 * down;
        }
        INK => {
            let ready = hold(t, [0.1, 0.5, 0.6, 0.75]);
            let shy = bump(t, 0.6, 2.5);
            p.stretch = 1.0 - 0.12 * ready + 0.10 * bump(t, 0.6, 1.1);
            p.open = 0.40 * ready - 0.35 * bump(t, 0.6, 1.3);
            p.lift = 0.26 * shy;
            p.pitch = -0.22 * shy;
            flap(p, 0.35 * wave(t, 3.0) * shy);
            a.eyes = if (0.6..2.0).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.scatter = (0.60..1.05).contains(&t).then_some(Glyph::Ink);
            a.snap = 3.0;
        }
        REACH => {
            let out = hold(t, [0.1, 0.7, 2.2, 2.9]);
            let hug = bump(t, 1.2, 2.4);
            p.raise = [(0.40 + 0.20 * wave(t, 1.6)) * out + 0.35 * hug; 2];
            p.open = 0.15 * out;
            p.pitch = 0.16 * hug;
            p.lift = 0.05 * out;
            flap(p, 0.20 * wave(t, 1.6) * out);
            a.eyes = if out > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        FLAP => {
            let go = hold(t, [0.1, 0.5, 2.4, 2.9]);
            flap(p, 0.62 * wave(t, 2.6) * go);
            p.lift = (0.12 - 0.04 * wave(t - 0.08, 2.6)) * go;
            p.head_roll = 0.14 * wave(t, 0.65) * go;
            p.coil = 0.10 * wave(t, 1.3) * go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        ROCKET => {
            let ready = hold(t, [0.1, 0.6, 0.8, 0.95]);
            let up = hold(t, [0.80, 1.25, 1.50, 2.70]);
            p.stretch = 1.0 - 0.14 * ready + 0.12 * bump(t, 0.8, 1.4);
            p.open = 0.50 * ready - 0.40 * bump(t, 0.8, 1.6) + 0.45 * bump(t, 1.5, 2.7);
            p.lift = 0.50 * up;
            p.yaw = over(t, 1.4, 2.7);
            p.look = 1.0 - up;
            flap(p, -0.40 * bump(t, 0.8, 1.6) + 0.35 * bump(t, 1.5, 2.7));
            a.scatter = (0.82..1.15).contains(&t).then_some(Glyph::Bubble);
            a.snap = 3.0;
        }
        Mood::Play => {
            p.pitch = over(t, 0.3, 2.1);
            p.lift = 0.34 * bump(t, 0.1, 2.4);
            p.open = 0.30 * bump(t, 0.2, 2.3);
            p.look = 1.0 - hold(t, [0.1, 0.3, 2.0, 2.4]);
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
        Mood::Hide => {
            slip_in(c, a, 1.0);
            a.posture.open = -0.35 * ramp(t, 0.5, 1.0);
        }
        Mood::Emerge => {
            rise(c, a, 0.9);
            a.posture.pitch = 0.0;
            a.posture.open = 0.40 * bump(t, 1.2, 1.9);
        }
        _ => {
            let beat = wave(t, 1.9);
            flap(p, 0.35 * wave(t, 3.8));
            p.coil = 0.25 * beat;
            p.open = 0.20;
            p.raise = [0.32 + 0.30 * beat, 0.32 - 0.30 * beat];
            p.roll = 0.10 * beat;
            p.lift = 0.05 * beat.abs();
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
    }
}
