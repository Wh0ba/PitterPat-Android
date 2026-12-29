use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Pump,
    speed: 3.8,
    push: 6.4,
    turn: 4.0,
    beat: 1.5,
    reach: 0.40,
    prone: 0.0,
    fins: 0.8,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.185, 0.0, 0.400), vec3(0.205, 0.200, 0.180)],
        thorax: [vec3(0.020, 0.0, 0.405), vec3(0.215, 0.200, 0.195)],
        belly: [vec3(-0.130, 0.0, 0.405), vec3(0.185, 0.155, 0.160)],
        rump: [vec3(-0.255, 0.0, 0.405), vec3(0.130, 0.098, 0.105)],
        throat: 0.180,
        tail: [vec3(-0.330, 0.0, 0.405), vec3(-0.560, 0.0, 0.390)],
        curl: vec2(-0.04, 0.02),
        wing: Some(Wing {
            root: vec3(0.050, 0.140, 0.310),
            bones: [0.075, 0.075, 0.065],
            folded: [vec3(-0.45, 0.80, -0.70); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(ball(HEAD, vec3(0.300, 0.0, 0.375), vec3(0.105, 0.115, 0.095), Paint::Fur, 0.09));
    f.tail_parts([0.076, 0.064, 0.052, 0.043, 0.036, 0.030], [Paint::Fur; 5], 0.85, &mut p);
    blade(&mut p, LUMBAR, [vec3(-0.090, 0.0, 0.545), vec3(-0.135, 0.0, 0.790)], [0.090, 0.032], Paint::Fur);
    flat_fins(
        &mut p,
        TAIL + 4,
        [vec3(-0.545, 0.020, 0.390), vec3(-0.640, 0.165, 0.388)],
        [0.068, 0.038],
        Paint::Fur,
    );
    wings(&f, [0.064, 0.070, 0.064, 0.042], 0.36, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(48.0, 5.0, -20.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.3, wag: 0.5, floppy: 0.0 },
            voice_hz: 520.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("resident", [0x5B6485, 0xFFFFFF, 0x4A5274, 0xA9B4CE], Pattern::Orca),
    coat("frost", [0x8FA3C6, 0xFFFFFF, 0x6F84AA, 0xCBD8EA], Pattern::Orca),
    coat("plum", [0x7C6C9C, 0xFFFAFF, 0x62527F, 0xC2B2DA], Pattern::Orca),
];

const SPY: Mood = Mood::Trick(0);
const SLAP: Mood = Mood::Trick(1);
const BACKSTROKE: Mood = Mood::Trick(2);
const SING: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Orca",
    ground: "#8fc2dc",
    grip: Grip::Belly,
    den: Den { kind: Kind::Ice, wide: 0.42 },
    moves: &[
        Move::new(SPY, "Pop up for a look", 3.6).seen(0.5),
        Move::new(SLAP, "Slap its tail", 2.8).heard(Sound::Play).seen(1.2),
        Move::new(BACKSTROKE, "Swim on its back", 4.0).seen(0.9),
        Move::new(SING, "Sing to its pod", 3.0).heard(Sound::Call).seen(0.6),
        Move::new(Mood::Play, "Breach", 2.2).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Drift off to sleep", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Rock from side to side", 3.0).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.pitch = 0.05 * wave(t, 0.24);
            p.roll = 0.06 * wave(t, 0.17);
            p.mouth = 0.4 * sometimes(t, 0.11, 0.7);
        }
        Mood::Nap => {
            lie_down(p, t, 0.0);
            p.settle *= 0.7;
            p.tail_pitch = -0.10 * ramp(t, 0.0, 1.5);
            p.wings = [-0.15 * ramp(t, 0.0, 1.5); 2];
        }
        SPY => {
            let up = hold(t, [0.2, 0.9, 2.7, 3.4]);
            p.pitch = -1.25 * up;
            p.head_pitch = 1.05 * up;
            p.lift = 0.20 * up;
            p.yaw = 0.9 * (ramp(t, 1.0, 1.6) - ramp(t, 1.9, 2.6));
            p.look = 1.0 - up;
            flap(p, up, 0.10 * wave(t, 1.0) * up);
        }
        SLAP => {
            let up = hold(t, [0.2, 0.6, 2.2, 2.7]);
            let slap = wave(t, 1.6);
            p.pitch = 0.50 * up;
            p.head_pitch = -0.20 * up;
            p.bend_pitch = -0.18 * up;
            p.tail_pitch = (0.35 + 0.35 * slap) * up;
            p.tail_curl = 0.14 * slap * up;
            p.look = 1.0 - 0.5 * up;
            a.scatter = (up > 0.5 && slap < -0.7).then_some(Glyph::Bubble);
            a.snap = 2.4;
        }
        BACKSTROKE => {
            let up = hold(t, [0.2, 0.9, 3.0, 3.7]);
            p.roll = PI * up;
            p.head_pitch = 0.20 * up;
            p.look = 1.0 - up;
            p.spread = [up; 2];
            p.wings = [0.6 * wave(t, 1.1) * up, -0.6 * wave(t, 1.1) * up];
            p.lift = 0.05 * up;
            a.drift = 0.45 * up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        SING => {
            let up = hold(t, [0.1, 0.5, 2.4, 2.9]);
            p.pitch = -0.30 * up;
            p.head_pitch = -0.30 * up;
            p.mouth = (0.7 + 0.25 * wave(t, 1.4)) * up;
            p.head_yaw = 0.16 * wave(t, 0.7) * up;
            p.look = 1.0 - up;
            a.eyes = if up > 0.5 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Play => {
            let air = bump(t, 0.35, 1.55);
            p.lift = 0.60 * air;
            p.pitch = -1.15 * hold(t, [0.15, 0.45, 0.80, 1.35]);
            p.roll = 1.5 * bump(t, 0.7, 1.7);
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.5, 1.8]);
            flap(p, air, 0.5 * air);
            a.scatter = ((0.30..0.45).contains(&t) || (1.45..1.65).contains(&t)).then_some(Glyph::Bubble);
            a.eyes = if air > 0.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        Mood::Hide => dive(c, a, 0.30, 0.0),
        Mood::Emerge => rise(c, a, 0.0),
        _ => {
            let beat = wave(t, 1.1);
            p.roll = 0.32 * beat;
            p.head_roll = -0.18 * beat;
            p.wings = [0.35 * beat, -0.35 * beat];
            p.spread = [0.8; 2];
            p.lift = 0.04 * wave(t, 2.2).abs();
            p.mouth = 0.5;
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
    }
}
