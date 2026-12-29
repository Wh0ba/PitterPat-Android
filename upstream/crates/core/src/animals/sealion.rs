use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Soar,
    speed: 4.0,
    push: 7.0,
    turn: 5.2,
    beat: 1.25,
    reach: 0.55,
    prone: 0.0,
    fins: 0.60,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.245, 0.0, 0.535), vec3(0.150, 0.150, 0.140)],
        thorax: [vec3(0.070, 0.0, 0.410), vec3(0.175, 0.170, 0.180)],
        belly: [vec3(-0.090, 0.0, 0.375), vec3(0.180, 0.155, 0.152)],
        rump: [vec3(-0.240, 0.0, 0.360), vec3(0.130, 0.108, 0.100)],
        throat: 0.132,
        tail: [vec3(-0.320, 0.0, 0.350), vec3(-0.510, 0.0, 0.340)],
        curl: vec2(0.05, 0.02),
        wing: Some(Wing {
            root: vec3(0.085, 0.140, 0.320),
            bones: [0.100, 0.100, 0.085],
            folded: [vec3(-0.15, 0.70, -0.75), vec3(-0.35, 0.60, -0.55), vec3(-0.55, 0.60, -0.25)],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    both(&mut p, [HEAD, HEAD], |bone, s| {
        ball(bone, vec3(0.372, 0.036 * s, 0.505), vec3(0.060, 0.052, 0.048), Paint::Light, 0.035)
    });
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        let ends = [vec3(0.215, 0.140 * s, 0.590), vec3(0.185, 0.176 * s, 0.592)];
        cone(bone, ends, [0.030, 0.024], Paint::Fur, 0.02)
    });
    f.tail_parts([0.080, 0.064, 0.052, 0.044, 0.038, 0.032], [Paint::Fur; 5], 1.0, &mut p);
    flat_fins(
        &mut p,
        TAIL + 4,
        [vec3(-0.485, 0.026, 0.342), vec3(-0.625, 0.100, 0.342)],
        [0.046, 0.036],
        Paint::Dark,
    );
    wings(&f, [0.074, 0.070, 0.060, 0.040], 0.40, Paint::Dark, &mut p);
    let b = f.finish(
        p,
        Nature {
            face: Face {
                nose_el: -1.0,
                nose_size: vec3(0.022, 0.026, 0.018),
                mouth: Mouth::Whisker,
                ..fish_face(37.0, 13.0, -18.0)
            },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.6, wag: 0.5, floppy: 0.2 },
            voice_hz: 235.0,
        },
    );
    Blueprint { ear: vec3(0.215, 0.140, 0.590), ..b }.swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("chestnut", [0xC79A7B, 0xF3DFC9, 0x9C7159, 0xF7C9C0], Pattern::Underside),
    coat("golden", [0xE6C692, 0xFBF0DA, 0xBD9763, 0xF7C9C0], Pattern::Underside),
    coat("cocoa", [0x94776B, 0xD6BFB0, 0x6E564E, 0xF7C9C0], Pattern::Underside),
    coat("silver", [0xBDB9BE, 0xF5F2F1, 0x8F8A94, 0xF7C9C0], Pattern::Underside),
];

const FISH: Mood = Mood::Trick(0);
const SALUTE: Mood = Mood::Trick(1);
const HANDSTAND: Mood = Mood::Trick(2);
const HONK: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Sea lion",
    ground: "#8cc3dd",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.38 },
    moves: &[
        Move::new(FISH, "Catch a fish", 3.8).heard(Sound::Happy).seen(0.7),
        Move::new(SALUTE, "Salute", 2.8).heard(Sound::Greet).seen(0.4),
        Move::new(HANDSTAND, "Stand on its flippers", 3.6).heard(Sound::Play).seen(1.1),
        Move::new(HONK, "Honk for everyone", 2.8).heard(Sound::Call).seen(0.7),
        Move::new(Mood::Play, "Corkscrew", 2.6).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Sunbathe", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Clap its flippers", 2.8).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn sit(p: &mut Posture, up: f32) {
    p.settle = up;
    p.pitch = -0.42 * up;
    p.head_pitch = 0.26 * up;
    p.tail_pitch = 0.30 * up;
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            let down = ramp(t, 0.4, 1.6);
            sit(p, 0.8 * down);
            p.head_roll = 0.22 * sometimes(t, 0.12, 0.4);
            p.head_pitch -= 0.10 * wave(t, 0.18) * down;
            p.tail_sway = 0.07 * wave(t, 0.4) * down;
        }
        Mood::Nap => {
            lie_down(p, t, 0.60);
            p.head_roll = -0.20 * ramp(t, 0.0, 1.4);
            p.wings = [0.25 * ramp(t, 0.0, 1.4); 2];
        }
        FISH => {
            let up = hold(t, [0.1, 0.5, 3.0, 3.6]);
            let toss = bump(t, 1.3, 2.1);
            sit(p, up);
            p.prop = hold(t, [0.4, 0.6, 2.9, 3.1]);
            p.head_pitch -= 0.35 * bump(t, 0.2, 0.8) + 0.45 * toss;
            p.head_roll = 0.18 * wave(t, 1.4) * up * (1.0 - toss);
            p.look = 1.0 - up;
            p.mouth = 0.6 * bump(t, 2.8, 3.3);
            a.eyes = if t > 0.8 && up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        SALUTE => {
            let up = hold(t, [0.1, 0.6, 2.0, 2.6]);
            sit(p, 1.3 * up);
            p.yaw = -0.60 * up;
            p.roll = -0.20 * up;
            p.wings = [0.0, (0.62 + 0.10 * wave(t, 3.0) * bump(t, 1.2, 2.2)) * up];
            p.tips = [0.0, 0.85 * up];
            p.spread = [0.0, up];
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        HANDSTAND => {
            let up = hold(t, [0.2, 0.9, 2.6, 3.4]);
            p.pitch = 0.85 * up;
            p.bend_pitch = -0.30 * up;
            p.head_pitch = -0.80 * up;
            p.lift = 0.08 * up;
            p.tail_pitch = 0.40 * up;
            p.tail_curl = 0.10 * up;
            p.roll = 0.08 * wave(t, 1.1) * up;
            p.wings = [-0.35 * up; 2];
            p.look = 1.0 - up;
            a.eyes = if up > 0.7 { Eyes::Happy } else { Eyes::Open };
        }
        HONK => {
            let up = hold(t, [0.1, 0.5, 2.2, 2.7]);
            let honk = wave(t, 1.9).max(0.0);
            sit(p, 1.2 * up);
            p.head_pitch = (-0.25 - 0.22 * honk) * up;
            p.mouth = honk * up;
            p.stretch = 1.0 + 0.03 * honk * up;
            p.head_yaw = 0.30 * wave(t, 0.45) * up;
            p.look = 1.0 - up;
            a.snap = 3.0;
        }
        Mood::Play => {
            p.roll = 2.0 * over(t, 0.3, 2.2);
            p.lift = 0.22 * bump(t, 0.1, 2.4);
            p.pitch = -0.25 * wave(t - 0.1, 0.45) * bump(t, 0.2, 2.4);
            p.look = 1.0 - hold(t, [0.1, 0.4, 2.1, 2.4]);
            a.scatter = (t.rem_euclid(0.18) < 0.05 && (0.4..2.0).contains(&t)).then_some(Glyph::Bubble);
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
        Mood::Hide => dive(c, a, 0.30, -0.5),
        Mood::Emerge => {
            rise(c, a, 0.0);
            a.posture.head_roll = -0.3 * bump(t, 1.4, 2.0);
        }
        _ => {
            let clap = wave(t, 2.6);
            sit(p, 1.6);
            p.wings = [-0.30 + 0.38 * clap; 2];
            p.mouth = 0.35 * clap.max(0.0);
            p.head_roll = 0.12 * wave(t, 1.3);
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
    }
}
