use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.19, 0.0, 0.365),
            waist: vec3(-0.01, 0.0, 0.390),
            neck: vec3(0.165, 0.0, 0.415),
            atlas: vec3(0.225, 0.0, 0.490),
            jaw: vec3(0.30, 0.0, 0.525),
            vertebrae: [7, 14, 6, 5, 10],
        },
        thorax: [vec3(0.085, 0.0, 0.340), vec3(0.190, 0.168, 0.180)],
        belly: [vec3(-0.06, 0.0, 0.325), vec3(0.190, 0.175, 0.170)],
        rump: [vec3(-0.190, 0.0, 0.320), vec3(0.178, 0.172, 0.180)],
        throat: [0.158, 0.152],
        head: [vec3(0.265, 0.0, 0.610), vec3(0.208, 0.240, 0.198)],
        ear: vec3(0.205, 0.164, 0.745),
        tail_from: vec3(-0.350, 0.0, 0.350),
        tail_to: vec3(-0.405, 0.0, 0.345),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.11, 0.100, 0.39),
            vec3(0.160, 0.108, 0.0),
            [0.6, 1.0, 0.92, 0.35],
            0.91,
            64.0,
            28.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.205, 0.100, 0.32),
            vec3(-0.150, 0.118, 0.0),
            [0.0, 1.0, 0.82, 0.48],
            0.82,
            16.0,
            0.0,
            vec3(1.0, 0.18, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.100, 0.084, 0.074, 0.068],
            paw: vec3(0.084, 0.072, 0.052),
            toes: 0.016,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.116, 0.090, 0.068, 0.062],
            paw: vec3(0.082, 0.072, 0.054),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(THORAX, vec3(0.095, 0.0, 0.485), vec3(0.120, 0.100, 0.072), Paint::Fur, 0.07));
    p.push(cone(
        HEAD,
        [vec3(0.385, 0.0, 0.562), vec3(0.480, 0.0, 0.552)],
        [0.094, 0.068],
        Paint::Light,
        0.035,
    ));
    p.push(ball(JAW, vec3(0.405, 0.0, 0.505), vec3(0.082, 0.072, 0.042), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.270, 0.140, 0.545), vec3(0.125, 0.118, 0.110), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.200, 0.172 * s, 0.768), vec3(0.040, 0.062, 0.062), Paint::Fur, 0.018)
    });
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.233, 0.172 * s, 0.770), vec3(0.016, 0.037, 0.037), Paint::Accent, 0.004)
    });
    p.push(ball(TAIL, vec3(-0.365, 0.0, 0.355), Vec3::splat(0.055), Paint::Fur, 0.02));
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 29.0,
                eye_el: 5.0,
                eye_size: vec2(0.028, 0.034),
                nose_el: -8.0,
                nose_size: vec3(0.022, 0.036, 0.024),
                mouth: Mouth::Whisker,
                mouth_el: -17.0,
                cheek: vec2(50.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT],
                lift: 0.080,
                supple: 0.4,
                sway: 0.09,
                max_speed: 3.0,
                max_turn: 3.8,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.8, wag: 0.1, floppy: 0.2 },
            voice_hz: 170.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("brown", [0xC99A7C, 0xF3DDC4, 0x9C7060, 0xF0BFAE], Pattern::Bear),
    coat("polar", [0xFFFBF2, 0xFFFFFF, 0xD9D3DC, 0xE6D6DA], Pattern::Bear),
    coat("black", [0x3F3B4A, 0xD9B391, 0x2B2835, 0x6B5F70], Pattern::Bear),
    coat("honey", [0xEFCB96, 0xFFF1D6, 0xC4935F, 0xF7C6B0], Pattern::Bear),
    coat("moon", [0x3F3D50, 0xF8EED8, 0x2B2A39, 0x6E667C], Pattern::Moon),
];

const HONEY: Mood = Mood::Trick(0);
const RUB: Mood = Mood::Trick(1);
const HELLO: Mood = Mood::Trick(2);
const ROLL: Mood = Mood::Trick(3);
const SLIDE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Bear",
    ground: "#a8cfa0",
    grip: Grip::Cling,
    den: Den { kind: Kind::Burrow, wide: 0.36 },
    moves: &[
        Move::new(HONEY, "Eat honey", 5.0).seen(0.4),
        Move::new(RUB, "Scratch its back", 3.8).seen(0.5),
        Move::new(HELLO, "Wave hello", 3.0).heard(Sound::Greet).seen(0.3),
        Move::new(ROLL, "Roll about", 3.6).seen(1.2),
        Move::new(SLIDE, "Slide on its belly", 3.0).seen(0.75),
        Move::new(Mood::Play, "Stand up and roar", 2.6).heard(Sound::Call).seen(0.6),
        Move::new(Mood::Nap, "Hibernate", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Dance", 3.0).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn slump() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -1.02,
        bend_pitch: 0.28,
        neck: 0.22,
        stretch: 0.98,
        feet: [
            vec3(0.02, -0.02, 0.19),
            vec3(0.02, 0.02, 0.19),
            vec3(0.31, 0.05, 0.04),
            vec3(0.31, -0.05, 0.04),
        ],
        ..Posture::STAND
    }
}

fn upright(up: f32) -> Posture {
    let paws = vec3(-0.02, -0.01, 0.42) * up;
    Posture {
        pitch: -1.12 * up,
        head_pitch: 0.06 * up,
        neck: 0.15 * up,
        lift: 0.10 * up,
        feet: [paws, mirror(paws, -1.0), vec3(0.06 * up, 0.02, 0.0), vec3(0.06 * up, -0.02, 0.0)],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(3) { slump() } else { sit() };
            let p = &mut a.posture;
            p.head_roll = 0.12 * wave(t, 0.16);
            p.head_yaw = 0.10 * wave(t, 0.11);
            p.ear_spread = [0.35 * flick(t, 4.7, 0.0), 0.35 * flick(t, 6.1, 1.8)];
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            p.stretch = 0.96 + 0.015 * wave(t, 0.18);
        }
        HONEY => {
            a.posture = slump();
            let p = &mut a.posture;
            let have = hold(t, [0.0, 0.25, 4.5, 4.8]);
            let lick = wave(t, 1.5) * hold(t, [0.6, 0.8, 4.0, 4.3]);
            p.prop = have;
            p.feet[0] = vec3(0.08, 0.00, 0.19 + 0.13 * have);
            p.feet[1] = vec3(0.08, 0.00, 0.19 + 0.13 * have);
            p.head_pitch = 0.16 * have + 0.08 * lick;
            p.mouth = 0.5 * lick.max(0.0);
            p.tongue = 0.9 * lick.max(0.0);
            p.look = 0.2;
            a.eyes = if (1.6..4.3).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        RUB => {
            let up = hold(t, [0.0, 0.5, 3.2, 3.8]);
            a.posture = upright(up);
            let p = &mut a.posture;
            let rub = wave(t, 1.7) * hold(t, [0.5, 0.8, 2.9, 3.2]);
            p.lift += (0.045 * rub - 0.02) * up;
            p.roll = 0.10 * wave(t, 0.85) * up;
            p.twist = 0.22 * rub;
            p.head_pitch -= 0.28 * up;
            p.head_roll = 0.15 * rub;
            p.look = 1.0 - up;
            a.eyes = if up > 0.7 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        HELLO => {
            a.posture = slump();
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.45, 2.3, 2.8]);
            p.feet[1] += vec3(-0.12, -0.24 - 0.09 * wave(t, 2.0), 0.48) * up;
            p.head_roll = 0.18 * up;
            p.roll = 0.05 * up;
            p.mouth = 0.5 * up;
            a.eyes = if (0.9..2.2).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        ROLL => {
            a.posture = on_back();
            let p = &mut a.posture;
            p.roll = PI + 0.55 * wave(t, 0.7);
            p.bend_pitch = 0.40;
            p.twist = 0.18 * wave(t - 0.1, 0.7);
            paddle(p, t, 1.2, 0.05);
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
        }
        SLIDE => {
            let p = &mut a.posture;
            let down = hold(t, [0.0, 0.4, 2.4, 2.9]);
            let glide = hold(t, [0.4, 0.6, 1.8, 2.3]);
            *p = Posture { settle: down, ..Posture::STAND };
            p.pitch = 0.05 * down;
            p.head_pitch = -0.12 * down;
            p.feet[0] = vec3(0.19, 0.05, 0.02) * down;
            p.feet[1] = vec3(0.19, -0.05, 0.02) * down;
            p.feet[2] = vec3(-0.20, 0.05, 0.02) * down;
            p.feet[3] = vec3(-0.20, -0.05, 0.02) * down;
            p.roll = 0.10 * wave(t, 0.9) * glide;
            p.mouth = 0.5 * glide;
            a.drift = 0.8 * glide;
            a.scatter = (glide > 0.5 && t.rem_euclid(0.3) < 0.04).then_some(Glyph::Dust);
            a.eyes = if glide > 0.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.6;
        }
        Mood::Play => {
            let up = hold(t, [0.0, 0.45, 2.0, 2.5]);
            let roar = hold(t, [0.55, 0.75, 1.55, 1.8]);
            a.posture = upright(up);
            let p = &mut a.posture;
            p.feet[0] += vec3(0.05, 0.10, 0.16) * roar;
            p.feet[1] += vec3(0.05, -0.10, 0.16) * roar;
            p.head_pitch -= 0.20 * roar;
            p.head_roll = 0.05 * wave(t, 6.0) * roar;
            p.mouth = roar;
            p.look = 0.5;
            a.snap = 2.2;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            p.den = hold(t, [0.0, 0.45, 1.80, 2.12]);
            let back = ramp(t, 0.45, 1.05);
            p.pitch = 0.20 * hold(t, [0.1, 0.3, 0.4, 0.6]) - 0.40 * back;
            p.tuck = ramp(t, 0.55, 0.85);
            p.sink = (c.tall + 0.80) * ramp(t, 0.95, 1.70);
            p.look = 1.0 - ramp(t, 0.8, 1.2);
            a.scatter = (t < 0.45 || (1.1..1.4).contains(&t)).then_some(Glyph::Dust);
            a.eyes = if t > 0.8 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Emerge => pop_up(c, a),
        _ => {
            let up = hold(t, [0.0, 0.4, 2.5, 3.0]);
            a.posture = upright(up);
            let p = &mut a.posture;
            let sway = wave(t, 1.3) * up;
            p.roll = 0.14 * sway;
            p.head_roll = -0.22 * sway;
            p.twist = 0.15 * sway;
            p.feet[0].z += 0.10 * sway;
            p.feet[1].z -= 0.10 * sway;
            p.mouth = 0.5 * up;
            a.eyes = Eyes::Happy;
            a.snap = 1.8;
        }
    }
}
