use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Pump,
    speed: 3.2,
    push: 5.6,
    turn: 4.4,
    beat: 1.5,
    reach: 0.44,
    prone: 0.0,
    fins: 0.10,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.235, 0.0, 0.445), vec3(0.150, 0.158, 0.140)],
        thorax: [vec3(0.060, 0.0, 0.390), vec3(0.165, 0.165, 0.160)],
        belly: [vec3(-0.090, 0.0, 0.385), vec3(0.170, 0.155, 0.150)],
        rump: [vec3(-0.235, 0.0, 0.385), vec3(0.135, 0.125, 0.115)],
        throat: 0.130,
        tail: [vec3(-0.320, 0.0, 0.375), vec3(-0.580, 0.0, 0.365)],
        curl: vec2(0.04, 0.02),
        wing: Some(Wing {
            root: vec3(0.095, 0.115, 0.300),
            bones: [0.065, 0.060, 0.055],
            folded: [vec3(-0.25, 0.25, -0.90), vec3(-0.45, -0.45, -0.60), vec3(-0.30, -0.95, -0.10)],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    both(&mut p, [HEAD, HEAD], |bone, s| {
        ball(bone, vec3(0.362, 0.040 * s, 0.408), vec3(0.060, 0.056, 0.050), Paint::Light, 0.035)
    });
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        ball(bone, vec3(0.195, 0.136 * s, 0.570), vec3(0.036, 0.040, 0.042), Paint::Fur, 0.02)
    });
    wings(&f, [0.052, 0.048, 0.042, 0.038], 0.80, Paint::Dark, &mut p);
    for s in [1.0, -1.0] {
        for toe in [vec3(-0.330, 0.265, 0.255), vec3(-0.430, 0.250, 0.255), vec3(-0.485, 0.175, 0.255)] {
            let ends = [vec3(-0.260, 0.095 * s, 0.290), mirror(toe, s)];
            p.push(fin(PELVIS, ends, [0.048, 0.044], vec3(0.0, -0.45 * s, 1.0), 0.50, Paint::Dark, 0.045));
        }
    }
    let at = f.tail();
    let r = [0.075, 0.085, 0.088, 0.082, 0.070, 0.052];
    for i in 0..TAIL_LINKS {
        p.push(fin(TAIL + i, [at[i], at[i + 1]], [r[i], r[i + 1]], Vec3::Z, 0.45, Paint::Fur, 0.035));
    }
    let b = f.finish(
        p,
        Nature {
            face: Face {
                nose_el: -2.0,
                nose_size: vec3(0.024, 0.030, 0.020),
                mouth: Mouth::Whisker,
                ..fish_face(36.0, 10.0, -19.0)
            },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.7, wag: 0.4, floppy: 0.0 },
            voice_hz: 520.0,
        },
    );
    Blueprint { ear: vec3(0.195, 0.136, 0.570), ..b }.swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("cocoa", [0x9A7868, 0xF6E6CF, 0x74594F, 0xF7C9C0], Pattern::Otter),
    coat("driftwood", [0xB3A199, 0xFBF3E6, 0x857570, 0xF7C9C0], Pattern::Otter),
    coat("pup", [0xD9B48C, 0xFFF3DC, 0xAE8A68, 0xF7C9C0], Pattern::Otter),
];

const CLAM: Mood = Mood::Trick(0);
const GROOM: Mood = Mood::Trick(1);
const PAWS: Mood = Mood::Trick(2);
const DIVE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Sea otter",
    ground: "#8fc9cf",
    grip: Grip::Belly,
    den: Den { kind: Kind::Weed, wide: 0.42 },
    moves: &[
        Move::new(CLAM, "Crack a clam", 4.4).heard(Sound::Happy).seen(1.2),
        Move::new(GROOM, "Groom its fur", 3.8).seen(0.9),
        Move::new(PAWS, "Hold its paws together", 3.8).heard(Sound::Greet).seen(1.2),
        Move::new(DIVE, "Dive for a snack", 3.4).heard(Sound::Call).seen(1.2),
        Move::new(Mood::Play, "Roll in the water", 2.8).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Sleep in the kelp", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Wave its paws", 2.8).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn float(p: &mut Posture, up: f32) {
    p.roll = PI * up;
    p.yaw = 2.5 * up;
    p.pitch = -0.75 * up;
    p.bend_pitch = 0.2 * up;
    p.head_pitch = 1.38 * up;
    p.look = 1.0 - up;
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            let up = ramp(t, 0.4, 1.8);
            float(p, up);
            flap(p, 0.3 * up, 0.08 * wave(t, 0.3) * up);
            p.head_roll = 0.15 * sometimes(t, 0.12, 0.4) * up;
            p.tail_sway = 0.08 * wave(t, 0.4) * up;
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 1.4);
            float(p, down);
            p.settle = down;
            p.head_roll = 0.22 * down;
            p.bend_yaw = 0.20 * down;
            p.tail_sway = 0.20 * down;
        }
        CLAM => {
            let up = hold(t, [0.2, 1.0, 3.4, 4.2]);
            let tap = wave(t, 2.0).max(0.0);
            let busy = hold(t, [1.0, 1.3, 2.9, 3.2]);
            float(p, up);
            p.prop = hold(t, [0.7, 1.0, 3.2, 3.5]);
            flap(p, 0.34 * (1.0 - tap) * busy, (0.45 - 0.75 * tap) * busy);
            a.eyes = if t > 2.8 { Eyes::Happy } else { Eyes::Open };
        }
        GROOM => {
            let up = hold(t, [0.1, 0.7, 3.0, 3.6]);
            let rub = wave(t, 1.4);
            let busy = hold(t, [0.6, 0.9, 2.8, 3.1]);
            p.roll = -0.55 * PI * up;
            p.head_pitch = 0.8 * up;
            p.head_yaw = 0.25 * wave(t, 0.9) * up;
            p.spread = [(0.22 + 0.22 * rub) * busy, (0.22 - 0.22 * rub) * busy];
            p.wings = [0.45 * rub * busy, -0.45 * rub * busy];
            p.look = 1.0 - up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        PAWS => {
            let up = hold(t, [0.2, 1.0, 2.9, 3.6]);
            float(p, up);
            p.roll += 0.10 * wave(t, 0.5) * up;
            p.tail_sway = 0.06 * wave(t, 0.5) * up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        DIVE => {
            p.settle = hold(t, [0.2, 0.9, 2.0, 2.8]);
            p.pitch = 0.9 * bump(t, 0.2, 1.6) - 0.7 * bump(t, 1.9, 3.1);
            p.head_pitch = 0.4 * bump(t, 0.2, 1.6) - 0.3 * bump(t, 1.9, 3.1);
            p.lift = 0.18 * bump(t, 2.2, 3.2);
            p.look = 1.0 - hold(t, [0.1, 0.4, 2.8, 3.2]);
            a.scatter = ((0.6..2.6).contains(&t) && t.rem_euclid(0.2) < 0.06).then_some(Glyph::Bubble);
            a.snap = 2.2;
        }
        Mood::Play => {
            p.roll = over(t, 0.3, 2.3);
            p.lift = 0.22 * bump(t, 0.1, 2.6);
            p.bend_yaw = 0.15 * wave(t, 0.8) * bump(t, 0.2, 2.4);
            p.look = 1.0 - hold(t, [0.1, 0.4, 2.2, 2.5]);
            a.scatter = (t.rem_euclid(0.2) < 0.05 && (0.4..2.2).contains(&t)).then_some(Glyph::Bubble);
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
        Mood::Hide => slip_in(c, a, 0.4),
        Mood::Emerge => rise(c, a, 0.3),
        _ => {
            let up = hold(t, [0.0, 0.35, 2.3, 2.8]);
            let beat = wave(t, 2.4);
            p.pitch = -0.8 * up;
            p.head_pitch = 0.2 * up;
            p.lift = 0.05 * beat.max(0.0) * up;
            flap(p, 0.6 * up, 0.0);
            p.wings = [0.35 * beat * up, -0.35 * beat * up];
            p.mouth = 0.4 * up;
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
    }
}
