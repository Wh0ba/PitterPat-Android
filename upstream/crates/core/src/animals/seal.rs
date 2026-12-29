use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 3.8,
    push: 6.8,
    turn: 5.0,
    beat: 1.6,
    reach: 0.42,
    prone: 0.0,
    fins: 0.35,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.205, 0.0, 0.440), vec3(0.170, 0.178, 0.160)],
        thorax: [vec3(0.030, 0.0, 0.390), vec3(0.205, 0.190, 0.185)],
        belly: [vec3(-0.110, 0.0, 0.380), vec3(0.200, 0.185, 0.175)],
        rump: [vec3(-0.250, 0.0, 0.375), vec3(0.145, 0.125, 0.115)],
        throat: 0.160,
        tail: [vec3(-0.330, 0.0, 0.370), vec3(-0.545, 0.0, 0.365)],
        curl: vec2(0.06, 0.03),
        wing: Some(Wing {
            root: vec3(0.075, 0.150, 0.300),
            bones: [0.070, 0.065, 0.050],
            folded: [vec3(-0.35, 0.65, -0.75), vec3(-0.50, 0.45, -0.60), vec3(-0.60, 0.35, -0.45)],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    both(&mut p, [HEAD, HEAD], |bone, s| {
        ball(bone, vec3(0.335, 0.040 * s, 0.400), vec3(0.060, 0.056, 0.050), Paint::Light, 0.035)
    });
    f.tail_parts([0.086, 0.068, 0.054, 0.044, 0.036, 0.030], [Paint::Fur; 5], 1.0, &mut p);
    flat_fins(
        &mut p,
        TAIL + 4,
        [vec3(-0.520, 0.020, 0.366), vec3(-0.655, 0.085, 0.366)],
        [0.044, 0.034],
        Paint::Fur,
    );
    wings(&f, [0.052, 0.050, 0.046, 0.034], 0.45, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                nose_el: -3.0,
                nose_size: vec3(0.020, 0.022, 0.015),
                mouth: Mouth::Whisker,
                ..fish_face(36.0, 10.0, -19.0)
            },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.8, wag: 0.5, floppy: 0.0 },
            voice_hz: 330.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("harbour", [0xBFC6D3, 0xF6F8FA, 0x8E97AA, 0xF7C9C0], Pattern::Spots),
    coat("pup", [0xF8F6F1, 0xFFFFFF, 0xCFCBC8, 0xF7C9C0], Pattern::Plain),
    coat("honey", [0xDDBE9B, 0xF8ECDC, 0xAF8D6E, 0xF7C9C0], Pattern::Underside),
    coat("night", [0x858AA6, 0xCFD3E2, 0x666B88, 0xF7C9C0], Pattern::Spots),
];

const BALANCE: Mood = Mood::Trick(0);
const CLAP: Mood = Mood::Trick(1);
const BANANA: Mood = Mood::Trick(2);
const BARK: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Seal",
    ground: "#a5cbe6",
    grip: Grip::Belly,
    den: Den { kind: Kind::Ice, wide: 0.38 },
    moves: &[
        Move::new(BALANCE, "Balance a ball", 4.4).heard(Sound::Play).seen(0.6),
        Move::new(CLAP, "Clap", 2.6).heard(Sound::Happy).seen(0.3),
        Move::new(BANANA, "Be a banana", 3.8).seen(1.3),
        Move::new(BARK, "Bark at nothing", 2.4).heard(Sound::Call).seen(0.7),
        Move::new(Mood::Play, "Roll about", 2.4).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Nap like a sausage", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Wriggle with joy", 2.8).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            let down = ramp(t, 0.4, 1.8);
            p.settle = down;
            p.bend_pitch = -0.20 * down;
            p.head_pitch = 0.10 * down;
            p.tail_pitch = 0.20 * down;
            p.head_roll = 0.30 * sometimes(t, 0.12, 0.5);
            p.tail_sway = 0.08 * wave(t, 0.4) * down;
            flap(p, 0.35 * down, 0.0);
        }
        Mood::Nap => {
            lie_down(p, t, -0.55);
            p.head_roll = 0.25 * ramp(t, 0.0, 1.4);
            p.wings = [0.15 * ramp(t, 0.0, 1.4); 2];
        }
        BALANCE => {
            let up = hold(t, [0.1, 0.6, 3.6, 4.2]);
            p.prop = hold(t, [0.3, 0.6, 3.5, 3.8]);
            p.settle = up;
            p.pitch = -0.45 * up;
            p.bend_pitch = -0.30 * up;
            p.head_pitch = (0.10 + 0.06 * wave(t, 1.3)) * up;
            p.head_yaw = 0.09 * wave(t + 0.2, 0.9) * up;
            p.head_roll = 0.10 * wave(t, 0.9) * up;
            p.look = 1.0 - up;
            flap(p, 0.7 * up, 0.12 * wave(t, 1.3) * up);
            a.eyes = if t > 2.4 { Eyes::Happy } else { Eyes::Open };
        }
        CLAP => {
            let up = hold(t, [0.1, 0.4, 2.0, 2.5]);
            let clap = wave(t, 3.0);
            p.settle = up;
            p.pitch = -0.80 * up;
            p.head_pitch = 0.45 * up;
            p.wings = [(-0.35 + 0.40 * clap) * up; 2];
            p.mouth = 0.4 * clap.max(0.0) * up;
            p.tail_pitch = 0.4 * up;
            p.look = 1.0 - 0.5 * up;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        BANANA => {
            let up = hold(t, [0.2, 0.9, 2.9, 3.6]);
            p.settle = up;
            p.bend_pitch = -0.62 * up;
            p.pitch = -0.10 * up;
            p.head_pitch = -0.30 * up;
            p.tail_pitch = 0.75 * up;
            p.tail_curl = 0.16 * up;
            p.look = 1.0 - up;
            p.wings = [0.25 * up; 2];
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        BARK => {
            let up = hold(t, [0.1, 0.4, 1.9, 2.3]);
            let arf = wave(t, 2.4).max(0.0);
            p.settle = up;
            p.pitch = -0.50 * up;
            p.head_pitch = (-0.15 - 0.22 * arf) * up;
            p.mouth = 1.0 * arf * up;
            p.lift = 0.02 * arf * up;
            flap(p, 0.6 * up, 0.0);
            a.snap = 3.2;
        }
        Mood::Play => {
            p.settle = hold(t, [0.0, 0.3, 2.0, 2.4]);
            p.roll = 2.0 * over(t, 0.3, 2.1);
            p.look = 1.0 - hold(t, [0.1, 0.4, 2.0, 2.3]);
            p.bend_pitch = 0.20 * bump(t, 0.2, 2.2);
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
        Mood::Hide => dive(c, a, 0.30, 0.6),
        Mood::Emerge => {
            rise(c, a, 0.0);
            a.posture.head_roll = 0.3 * bump(t, 1.4, 2.0);
        }
        _ => {
            p.settle = 1.0;
            wiggle(p, t, 1.9, 0.9);
            p.bend_pitch = -0.25;
            p.tail_pitch = 0.35;
            flap(p, 0.6, 0.35 * wave(t, 3.8));
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
