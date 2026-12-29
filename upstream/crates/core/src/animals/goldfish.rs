use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 2.8,
    push: 6.0,
    turn: 5.2,
    beat: 1.9,
    reach: 0.50,
    prone: 0.0,
    fins: 0.5,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.115, 0.0, 0.420), vec3(0.185, 0.180, 0.175)],
        thorax: [vec3(-0.010, 0.0, 0.410), vec3(0.190, 0.185, 0.195)],
        belly: [vec3(-0.110, 0.0, 0.405), vec3(0.155, 0.150, 0.170)],
        rump: [vec3(-0.200, 0.0, 0.410), vec3(0.095, 0.080, 0.100)],
        throat: 0.165,
        tail: [vec3(-0.250, 0.0, 0.415), vec3(-0.560, 0.0, 0.390)],
        curl: vec2(0.05, -0.05),
        wing: Some(Wing {
            root: vec3(0.030, 0.145, 0.335),
            bones: [0.055, 0.055, 0.050],
            folded: [vec3(-0.65, 0.65, -0.60); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    cheeks(&mut p, vec3(0.120, 0.120, 0.490), vec3(0.075, 0.070, 0.065), Paint::Fur);
    f.tail_parts([0.058, 0.060, 0.078, 0.094, 0.104, 0.098], [Paint::Fur; 5], 0.26, &mut p);
    for i in 1..5 {
        let at = f.tail();
        let wide = 0.022 + 0.030 * i as f32;
        let ends = [at[i], at[i + 1]].map(|v| v - Vec3::Z * 0.020);
        for s in [1.0, -1.0] {
            let ends = [ends[0] + Vec3::Y * s * (wide - 0.030), ends[1] + Vec3::Y * s * wide];
            p.push(fin(TAIL + i, ends, [0.040, 0.058], vec3(0.0, 0.55 * s, 1.0), 0.32, Paint::Fur, 0.03));
        }
    }
    blade(&mut p, THORAX, [vec3(-0.010, 0.0, 0.580), vec3(-0.150, 0.0, 0.660)], [0.070, 0.050], Paint::Fur);
    wings(&f, [0.044, 0.056, 0.060, 0.044], 0.34, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(47.0, 6.0, -14.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.4, wag: 0.7, floppy: 0.0 },
            voice_hz: 780.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("gold", [0xFFB877, 0xFFF1D8, 0xE38F58, 0xFF9F70], Pattern::Veil),
    coat("red cap", [0xFFFBF6, 0xFFFFFF, 0xE8C9C4, 0xFF8F86], Pattern::Veil),
    coat("black moor", [0x77718F, 0xB4AECA, 0x5A5472, 0x6C6584], Pattern::Veil),
    coat("calico", [0xFFF7EF, 0xFFFFFF, 0x7E7C9C, 0xFFB07E], Pattern::Patches),
];

const BEG: Mood = Mood::Trick(0);
const BUBBLES: Mood = Mood::Trick(1);
const SWISH: Mood = Mood::Trick(2);
const STARE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Goldfish",
    ground: "#9bd3ea",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Weed, wide: 0.35 },
    moves: &[
        Move::new(BEG, "Beg for food", 3.2).heard(Sound::Greet).seen(0.5),
        Move::new(BUBBLES, "Blow bubbles", 3.0).seen(0.7),
        Move::new(SWISH, "Swish its veil", 3.2).heard(Sound::Happy).seen(2.0),
        Move::new(STARE, "Stare at you", 3.4).seen(0.1),
        Move::new(Mood::Play, "Swim in circles", 2.8).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Sink to the gravel", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Wag like a puppy", 2.8).heard(Sound::Happy).seen(0.9),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.6, 0.40);
            p.mouth = 0.30 * wave(t, 0.8).max(0.0);
            flap(p, 0.2, 0.25 * wave(t, 1.2));
        }
        Mood::Nap => {
            lie_down(p, t, 0.0);
            p.pitch = 0.10 * ramp(t, 0.0, 1.4);
            p.tail_curl = -0.03 * ramp(t, 0.0, 1.4);
        }
        BEG => {
            let up = hold(t, [0.1, 0.6, 2.6, 3.1]);
            p.pitch = -0.75 * up;
            p.head_pitch = -0.05 * up;
            p.lift = (0.18 + 0.04 * wave(t, 2.0)) * up;
            p.mouth = (0.45 + 0.45 * wave(t, 2.0)) * up;
            p.look = 1.0 - 0.7 * up;
            flap(p, up, 0.5 * wave(t, 2.6) * up);
            p.tail_sway = 0.14 * wave(t, 2.0) * up;
            a.snap = 2.2;
        }
        BUBBLES => {
            let go = hold(t, [0.1, 0.4, 2.4, 2.9]);
            let blow = wave(t, 1.2).max(0.0);
            p.mouth = 0.75 * blow * go;
            p.head_pitch = (-0.18 - 0.08 * blow) * go;
            p.stretch = 1.0 + 0.04 * (1.0 - blow) * go;
            p.pitch = -0.15 * go;
            a.scatter = (go > 0.5 && blow > 0.6).then_some(Glyph::Bubble);
        }
        SWISH => {
            let go = hold(t, [0.1, 0.6, 2.6, 3.1]);
            p.tail_yaw = 0.45 * wave(t, 0.75) * go;
            p.tail_sway = 0.24 * wave(t - 0.22, 0.75) * go;
            p.bend_yaw = -0.25 * wave(t, 0.75) * go;
            p.head_yaw = 0.5 * go;
            p.pitch = 0.12 * go;
            a.eyes = if go > 0.6 { Eyes::Asleep } else { Eyes::Open };
        }
        STARE => {
            let near = hold(t, [0.2, 0.9, 2.7, 3.2]);
            p.reach = 0.12 * near;
            p.head_roll = 0.24 * (ramp(t, 1.3, 1.6) - ramp(t, 2.3, 2.7));
            p.stretch = 1.0 + 0.03 * near;
            p.mouth = 0.3 * bump(t, 1.8, 2.2);
            a.drift = 0.25 * bump(t, 0.2, 1.2);
        }
        Mood::Play => {
            let go = hold(t, [0.1, 0.5, 2.2, 2.7]);
            p.yaw = -over(t, 0.2, 2.5);
            p.bend_yaw = -0.40 * go;
            p.roll = 0.22 * go;
            p.tail_sway = 0.10 * go + 0.14 * wave(t, 2.6) * go;
            p.look = 1.0 - go;
            a.drift = 1.2 * go;
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
        Mood::Hide => {
            slip_in(c, a, 0.7);
            a.posture.pitch = 0.4 * ramp(t, 0.6, 1.0);
        }
        Mood::Emerge => rise(c, a, 0.2),
        _ => {
            wiggle(p, t, 1.8, 1.25);
            p.tail_yaw = 0.30 * wave(t, 1.8);
            p.mouth = 0.4;
            flap(p, 0.7, 0.3 * wave(t, 3.6));
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
