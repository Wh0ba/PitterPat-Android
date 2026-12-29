use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 3.6,
    push: 8.0,
    turn: 6.0,
    beat: 2.4,
    reach: 0.44,
    prone: 0.0,
    fins: 0.5,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.120, 0.0, 0.420), vec3(0.185, 0.145, 0.190)],
        thorax: [vec3(0.000, 0.0, 0.430), vec3(0.195, 0.132, 0.215)],
        belly: [vec3(-0.115, 0.0, 0.430), vec3(0.165, 0.100, 0.180)],
        rump: [vec3(-0.215, 0.0, 0.425), vec3(0.095, 0.062, 0.100)],
        throat: 0.150,
        tail: [vec3(-0.270, 0.0, 0.425), vec3(-0.440, 0.0, 0.425)],
        curl: vec2(0.0, 0.0),
        wing: Some(Wing {
            root: vec3(0.045, 0.112, 0.400),
            bones: [0.052, 0.052, 0.042],
            folded: [vec3(-0.85, 0.60, 0.15); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(ball(HEAD, vec3(0.270, 0.0, 0.395), vec3(0.062, 0.062, 0.058), Paint::Fur, 0.06));
    f.tail_parts([0.052, 0.050, 0.062, 0.074, 0.080, 0.070], [Paint::Fur; 5], 0.36, &mut p);
    let tip = [vec3(-0.420, 0.0, 0.440), vec3(-0.510, 0.0, 0.545)];
    let low = tip.map(|v| v.with_z(0.850 - v.z));
    [tip, low].into_iter().for_each(|ends| blade(&mut p, TAIL + 4, ends, [0.044, 0.024], Paint::Fur));
    blade(&mut p, THORAX, [vec3(0.020, 0.0, 0.625), vec3(-0.190, 0.0, 0.585)], [0.052, 0.044], Paint::Dark);
    blade(&mut p, LUMBAR, [vec3(-0.060, 0.0, 0.245), vec3(-0.190, 0.0, 0.290)], [0.044, 0.038], Paint::Dark);
    wings(&f, [0.044, 0.054, 0.056, 0.042], 0.36, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(46.0, 12.0, -10.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.2, wag: 0.5, floppy: 0.0 },
            voice_hz: 700.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("blue", [0x82B6F6, 0xE6F2FF, 0x5A639C, 0xFFE08A], Pattern::Tang),
    coat("yellow", [0xFFE07E, 0xFFF9DC, 0xDDB45C, 0xFFF1B4], Pattern::Plain),
    coat("purple", [0xB49BE6, 0xF1E9FF, 0x7F68B8, 0xFFE08A], Pattern::Tang),
];

const FORGET: Mood = Mood::Trick(0);
const FAINT: Mood = Mood::Trick(1);
const NIBBLE: Mood = Mood::Trick(2);
const HUM: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Tang",
    ground: "#ffd98c",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Weed, wide: 0.34 },
    moves: &[
        Move::new(FORGET, "Forget what it was doing", 3.6).seen(0.6),
        Move::new(FAINT, "Play dead", 4.0).seen(0.9),
        Move::new(NIBBLE, "Nibble some algae", 3.2).seen(1.2),
        Move::new(HUM, "Hum a tune", 3.0).heard(Sound::Call).seen(0.6),
        Move::new(Mood::Play, "Loop round", 2.2).heard(Sound::Play).seen(1.2),
        Move::new(Mood::Nap, "Lean on a rock", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Bob about", 2.8).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.pitch = 0.09 * wave(t, 0.37);
            p.lift = 0.03 * wave(t, 0.29);
            p.head_yaw = 0.30 * sometimes(t, 0.17, 0.5);
            flap(p, 0.4, 0.3 * wave(t, 1.8));
        }
        Mood::Nap => {
            lie_down(p, t, 0.45);
            p.pitch = -0.08 * ramp(t, 0.0, 1.4);
        }
        FORGET => {
            let go = hold(t, [0.1, 0.3, 3.0, 3.5]);
            p.yaw = 0.5 * ramp(t, 0.2, 0.5) - 1.0 * ramp(t, 1.0, 1.3) + 0.5 * ramp(t, 2.8, 3.2);
            p.head_roll = 0.36 * hold(t, [1.5, 1.8, 2.5, 2.8]);
            p.head_pitch = -0.22 * hold(t, [1.5, 1.8, 2.5, 2.8]);
            p.look = 1.0 - go;
            p.mouth = 0.35 * hold(t, [1.7, 1.8, 2.3, 2.5]);
            a.eyes = if t > 2.9 && t < 3.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        FAINT => {
            let down = hold(t, [0.2, 0.9, 3.2, 3.7]);
            p.roll = 1.45 * down;
            p.settle = down;
            p.look = 1.0 - down;
            p.mouth = 0.4 * down;
            p.tail_sway = 0.03 * wave(t, 0.8) * down;
            a.eyes = if down > 0.5 && !(2.2..2.5).contains(&t) { Eyes::Asleep } else { Eyes::Open };
            a.snap = 1.8;
        }
        NIBBLE => {
            let down = hold(t, [0.1, 0.6, 2.6, 3.1]);
            p.pitch = (0.55 + 0.08 * wave(t, 2.8)) * down;
            p.head_pitch = 0.10 * wave(t, 2.8) * down;
            p.lift = -0.05 * down;
            p.mouth = 0.35 * wave(t, 2.8).max(0.0) * down;
            p.look = 1.0 - down;
            a.snap = 2.4;
        }
        HUM => {
            let go = hold(t, [0.1, 0.5, 2.4, 2.9]);
            let beat = wave(t, 1.2);
            p.roll = 0.16 * beat * go;
            p.head_roll = 0.14 * beat * go;
            p.lift = 0.05 * beat.abs() * go;
            p.head_pitch = -0.14 * go;
            a.eyes = if go > 0.5 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Play => {
            let go = bump(t, 0.1, 2.0);
            p.pitch = -over(t, 0.25, 1.75);
            p.lift = 0.40 * go;
            p.tail_sway = 0.18 * wave(t, 3.0) * go;
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.7, 2.0]);
            a.drift = 1.0 * go;
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
        Mood::Hide => {
            slip_in(c, a, -0.5);
            a.posture.pitch = 0.7 * ramp(t, 0.6, 1.0);
        }
        Mood::Emerge => rise(c, a, 0.4),
        _ => {
            let beat = wave(t, 1.6);
            p.lift = 0.10 * beat.abs();
            p.pitch = -0.20 * wave(t + 0.1, 3.2);
            p.tail_sway = 0.14 * wave(t, 3.2);
            flap(p, 1.0, 0.5 * wave(t, 3.2));
            p.mouth = 0.45;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
