use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 2.7,
    push: 3.4,
    turn: 2.8,
    beat: 1.15,
    reach: 0.40,
    prone: 0.0,
    fins: 0.9,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.215, 0.0, 0.390), vec3(0.200, 0.235, 0.165)],
        thorax: [vec3(0.050, 0.0, 0.400), vec3(0.215, 0.205, 0.185)],
        belly: [vec3(-0.110, 0.0, 0.405), vec3(0.200, 0.165, 0.165)],
        rump: [vec3(-0.250, 0.0, 0.415), vec3(0.150, 0.110, 0.115)],
        throat: 0.180,
        tail: [vec3(-0.340, 0.0, 0.420), vec3(-0.640, 0.0, 0.445)],
        curl: vec2(0.02, 0.02),
        wing: Some(Wing {
            root: vec3(0.070, 0.150, 0.315),
            bones: [0.085, 0.085, 0.070],
            folded: [vec3(-0.35, 1.0, -0.40); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    f.tail_parts([0.092, 0.078, 0.064, 0.054, 0.048, 0.042], [Paint::Fur; 5], 0.8, &mut p);
    blade(&mut p, LUMBAR, [vec3(-0.120, 0.0, 0.540), vec3(-0.200, 0.0, 0.665)], [0.090, 0.042], Paint::Fur);
    blade(&mut p, TAIL + 4, [vec3(-0.600, 0.0, 0.460), vec3(-0.705, 0.0, 0.610)], [0.076, 0.040], Paint::Fur);
    blade(&mut p, TAIL + 4, [vec3(-0.600, 0.0, 0.430), vec3(-0.680, 0.0, 0.310)], [0.066, 0.036], Paint::Fur);
    wings(&f, [0.075, 0.066, 0.050, 0.030], 0.34, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { mouth: Mouth::Grin, ..fish_face(50.0, 3.0, -9.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.6, wag: 0.3, floppy: 0.0 },
            voice_hz: 105.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("reef", [0x8FAECB, 0xF7FBFD, 0x6B8AAC, 0xEEF6FB], Pattern::Starry),
    coat("dusk", [0xA6A2D2, 0xFBF7FF, 0x7F7AB2, 0xF6EDFF], Pattern::Starry),
    coat("lagoon", [0x86C2C6, 0xF6FDFB, 0x5F9BA4, 0xE9FBF4], Pattern::Starry),
];

const GULP: Mood = Mood::Trick(0);
const STAND_UP: Mood = Mood::Trick(1);
const BELLY: Mood = Mood::Trick(2);
const WAVE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Whale shark",
    ground: "#7fb6dc",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.44 },
    moves: &[
        Move::new(GULP, "Gulp some plankton", 3.6).seen(0.5),
        Move::new(STAND_UP, "Feed standing up", 4.4).seen(0.9),
        Move::new(BELLY, "Show its belly", 3.8).heard(Sound::Happy).seen(0.8),
        Move::new(WAVE, "Wave a fin", 2.6).heard(Sound::Greet).seen(0.5),
        Move::new(Mood::Play, "Do a slow barrel roll", 2.6).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Rest on the sand", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Wiggle all over", 3.0).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.roll = 0.05 * wave(t, 0.16);
            p.pitch = 0.04 * wave(t, 0.11);
            p.mouth = 0.35 * sometimes(t, 0.10, 0.6);
        }
        Mood::Nap => {
            lie_down(p, t, 0.10);
            p.bend_yaw = 0.14;
        }
        GULP => {
            let wide = hold(t, [0.3, 0.8, 2.8, 3.3]);
            p.mouth = 1.25 * wide;
            p.pitch = -0.16 * wide;
            p.look = 1.0 - 0.7 * wide;
            p.head_yaw = 0.24 * wave(t, 0.45) * wide;
            a.drift = 0.35 * wide;
            a.scatter = (wide > 0.5 && wave(t, 1.5) > 0.6).then_some(Glyph::Bubble);
        }
        STAND_UP => {
            let up = hold(t, [0.2, 1.1, 3.4, 4.2]);
            p.pitch = -1.12 * up;
            p.head_pitch = -0.45 * up;
            p.lift = (0.12 + 0.04 * wave(t, 0.8)) * up;
            p.mouth = (0.7 + 0.5 * wave(t, 0.8)) * up;
            p.look = 1.0 - up;
            flap(p, up, 0.25 * wave(t, 0.8) * up);
        }
        BELLY => {
            let up = hold(t, [0.2, 1.1, 2.8, 3.6]);
            p.roll = PI * up;
            p.lift = 0.06 * up;
            p.head_pitch = 0.25 * up;
            p.look = 1.0 - up;
            flap(p, up, 0.35 * wave(t, 1.0) * up);
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        WAVE => {
            let up = hold(t, [0.1, 0.5, 2.0, 2.5]);
            p.yaw = -0.75 * up;
            p.roll = -0.24 * up;
            p.pitch = -0.12 * up;
            p.lift = 0.06 * up;
            p.wings = [-0.1 * up, (0.85 + 0.45 * wave(t, 1.6)) * up];

            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            p.roll = over(t, 0.3, 2.2);
            p.lift = 0.14 * bump(t, 0.1, 2.4);
            flap(p, bump(t, 0.1, 2.4), 0.2 * bump(t, 0.1, 2.4));
            p.look = 1.0 - hold(t, [0.2, 0.5, 2.0, 2.4]);
            a.drift = 0.7 * bump(t, 0.2, 2.3);
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
        Mood::Hide => dive(c, a, 0.14, 0.5),
        Mood::Emerge => rise(c, a, 0.4),
        _ => {
            wiggle(p, t, 1.0, 1.0);
            p.lift = 0.05 * wave(t, 1.0).abs();
            flap(p, 0.8, 0.25 * wave(t, 1.0));
            a.eyes = Eyes::Happy;
            a.snap = 1.8;
        }
    }
}
