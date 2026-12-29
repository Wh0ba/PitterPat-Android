use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.175, 0.0, 0.330),
            waist: vec3(-0.02, 0.0, 0.355),
            neck: vec3(0.125, 0.0, 0.390),
            atlas: vec3(0.180, 0.0, 0.480),
            jaw: vec3(0.255, 0.0, 0.520),
            vertebrae: [7, 12, 7, 3, 24],
        },
        thorax: [vec3(0.075, 0.0, 0.325), vec3(0.135, 0.118, 0.130)],
        belly: [vec3(-0.045, 0.0, 0.310), vec3(0.140, 0.118, 0.122)],
        rump: [vec3(-0.160, 0.0, 0.300), vec3(0.128, 0.122, 0.126)],
        throat: [0.108, 0.108],
        head: [vec3(0.215, 0.0, 0.615), vec3(0.188, 0.218, 0.198)],
        ear: vec3(0.190, 0.205, 0.625),
        tail_from: vec3(-0.275, 0.0, 0.335),
        tail_to: vec3(-0.835, 0.0, 0.335),
        tail_rest: vec2(0.30, 0.52),
        fore: Limb::new(
            vec3(0.095, 0.080, 0.360),
            vec3(0.150, 0.092, 0.0),
            [0.55, 1.0, 1.0, 0.30],
            0.90,
            78.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.170, 0.080, 0.300),
            vec3(-0.130, 0.102, 0.0),
            [0.0, 1.0, 0.95, 0.55],
            0.82,
            20.0,
            0.0,
            vec3(1.0, 0.2, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.066, 0.054, 0.048, 0.044],
            paw: vec3(0.060, 0.050, 0.040),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.090, 0.066, 0.050, 0.045],
            paw: vec3(0.068, 0.050, 0.040),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.352, 0.0, 0.550), vec3(0.078, 0.108, 0.070), Paint::Light, 0.045));
    p.push(ball(JAW, vec3(0.325, 0.0, 0.512), vec3(0.066, 0.078, 0.040), Paint::Light, 0.035));
    cheeks(&mut p, vec3(0.235, 0.120, 0.565), vec3(0.118, 0.100, 0.100), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.185, 0.248 * s, 0.632), vec3(0.036, 0.068, 0.076), Paint::Fur, 0.012)
    });
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.212, 0.254 * s, 0.630), vec3(0.018, 0.044, 0.051), Paint::Light, 0.004)
    });
    p.push(ball(HEAD, vec3(0.225, 0.0, 0.788), vec3(0.074, 0.070, 0.044), Paint::Fur, 0.05));
    bare_paws(&mut p, Paint::Dark);
    f.tail_parts([0.044, 0.042, 0.041, 0.041, 0.042, 0.044], [Paint::Fur; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 25.0,
                eye_el: 4.0,
                eye_size: vec2(0.028, 0.035),
                nose_el: -11.0,
                nose_size: vec3(0.0, 0.017, 0.010),
                mouth: Mouth::Smile,
                mouth_el: -22.0,
                cheek: vec2(42.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.090,
                supple: 0.8,
                sway: 0.05,
                max_speed: 3.8,
                max_turn: 4.8,
                thrust: 15.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.3, wag: 0.3, floppy: 0.2 },
            voice_hz: 620.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("cocoa", [0xB58A78, 0xFBE3CC, 0x85656A, 0xA47A6C], Pattern::Ape),
    coat("golden", [0xF6CB82, 0xFFF0D8, 0xB88A62, 0xE9B46E], Pattern::Ape),
    coat("snow", [0xE9E1DC, 0xF9BDB4, 0xB9A7AC, 0xD6CAC8], Pattern::Ape),
    coat("dusk", [0x7F7894, 0xF6E3D6, 0x5C566F, 0x6E6783], Pattern::Ape),
];

const BANANA: Mood = Mood::Trick(0);
const WISE: Mood = Mood::Trick(1);
const CHEEKY: Mood = Mood::Trick(2);
const SCRATCH: Mood = Mood::Trick(3);
const DANGLE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Monkey",
    ground: "#b5d79a",
    grip: Grip::Cling,
    den: Den { kind: Kind::Leaves, wide: 0.34 },
    moves: &[
        Move::new(BANANA, "Eat a banana", 4.6).seen(0.4),
        Move::new(WISE, "See, hear and speak no evil", 6.0).seen(0.2),
        Move::new(CHEEKY, "Pull a face", 2.6).heard(Sound::Call).seen(0.35),
        Move::new(SCRATCH, "Scratch its head", 3.0).seen(0.5),
        Move::new(DANGLE, "Stand on its hands", 3.4).seen(1.1),
        Move::new(Mood::Play, "Backflip", 1.8).heard(Sound::Play).seen(1.35),
        Move::new(Mood::Nap, "Curl up", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Jump for joy", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn squat() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.80,
        bend_pitch: 0.26,
        neck: 0.18,
        tail_pitch: 0.55,
        feet: [
            vec3(-0.02, 0.02, 0.0),
            vec3(-0.02, -0.02, 0.0),
            vec3(0.22, 0.05, 0.02),
            vec3(0.22, -0.05, 0.02),
        ],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = squat();
            let p = &mut a.posture;
            p.head_roll = 0.16 * wave(t, 0.23);
            p.head_yaw = 0.18 * wave(t, 0.13);
            p.tail_yaw = 0.22 * wave(t, 0.31);
            p.tail_curl = 0.10 * wave(t, 0.24);
        }
        Mood::Nap => {
            a.posture = curl();
            a.posture.tail_sway = 0.45;
        }
        BANANA => {
            a.posture = squat();
            let p = &mut a.posture;
            let have = hold(t, [0.0, 0.25, 4.1, 4.4]);
            let bite = wave(t, 2.2) * hold(t, [0.6, 0.8, 3.7, 4.0]);
            p.prop = have;
            p.feet[0] = vec3(0.10, -0.02, 0.40) * have;
            p.head_pitch = 0.06 * have + 0.05 * bite;
            p.mouth = 0.5 * bite.max(0.0);
            p.look = 0.3;
            p.tail_yaw = 0.3 * wave(t, 0.8);
            a.eyes = if (1.4..3.8).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        WISE => {
            a.posture = squat();
            let p = &mut a.posture;
            let see = hold(t, [0.1, 0.4, 1.6, 1.9]);
            let hear = hold(t, [1.9, 2.2, 3.5, 3.8]);
            let speak = hold(t, [3.8, 4.1, 5.3, 5.7]);
            for (paw, s) in [(0, 1.0), (1, -1.0)] {
                p.feet[paw] += vec3(0.24, -0.010 * s, 0.78) * see
                    + vec3(0.03, 0.17 * s, 0.70) * hear
                    + vec3(0.25, -0.050 * s, 0.60) * speak;
            }
            p.head_pitch = 0.08 * see - 0.04 * hear;
            p.head_roll = 0.10 * wave(t, 0.7) * hear;
            p.look = 0.25;
            a.eyes = if see > 0.4 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.0;
        }
        CHEEKY => {
            a.posture = squat();
            let p = &mut a.posture;
            let on = hold(t, [0.1, 0.35, 1.9, 2.3]);
            let wag = wave(t, 3.0) * on;
            p.feet[0] += vec3(0.0, 0.17, 0.56 + 0.03 * wag) * on;
            p.feet[1] += vec3(0.0, -0.17, 0.56 - 0.03 * wag) * on;
            p.head_roll = 0.16 * wag;
            p.tongue = 0.24 * on;
            p.mouth = 0.6 * on;
            p.ear_spread = [0.3 * wag, 0.3 * wag];
            a.eyes = if on > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        SCRATCH => {
            a.posture = squat();
            let p = &mut a.posture;
            let on = hold(t, [0.1, 0.45, 2.3, 2.7]);
            p.feet[0] += vec3(-0.04, 0.10, 0.68 + 0.03 * wave(t, 4.0)) * on;
            p.head_roll = 0.22 * on;
            p.head_pitch = -0.08 * on;
            p.look = 1.0 - 0.7 * on;
            p.tail_yaw = 0.25 * wave(t, 0.6);
            a.snap = 2.0;
        }
        DANGLE => {
            let p = &mut a.posture;
            let up = hold(t, [0.0, 0.55, 2.7, 3.2]);
            let wobble = wave(t, 1.1) * up;
            p.pitch = 0.95 * up;
            p.head_pitch = -0.45 * up;
            p.lift = -0.04 * up;
            p.roll = 0.07 * wobble;
            p.feet[2] = vec3(0.02 + 0.05 * wobble, 0.04, 0.66) * up;
            p.feet[3] = vec3(0.02 - 0.05 * wobble, -0.04, 0.66) * up;
            p.tail_yaw = 0.3 * wobble;
            p.look = 1.0 - up;
            p.mouth = 0.4 * up;
            a.eyes = if up > 0.8 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.0, 0.18, 0.22, 0.34]);
            let air = bump(t, 0.26, 1.02);
            let land = hold(t, [0.98, 1.06, 1.12, 1.4]);
            p.settle = 0.7 * crouch + 0.5 * land;
            p.pitch = -TAU * ramp(t, 0.28, 1.0);
            p.head_pitch = -TAU * ramp(t, 0.28, 1.0) + 0.3 * air;
            p.bend_pitch = 0.45 * air;
            p.lift = 0.62 * air;
            p.tuck = air;
            p.look = 1.0 - ramp(t, 0.1, 0.25) + ramp(t, 1.1, 1.3);
            p.mouth = 0.6;
            a.eyes = if (0.2..1.5).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        Mood::Hide => {
            plunge(c, a, 0.30);
            a.scatter = (t > 1.02 && t < 1.45).then_some(Glyph::Dust);
        }
        Mood::Emerge => pop_up(c, a),
        _ => {
            a.posture = squat();
            let p = &mut a.posture;
            let hop = wave(t, 1.5).abs() * hold(t, [0.0, 0.2, 2.4, 2.8]);
            let up = hold(t, [0.0, 0.3, 2.4, 2.8]);
            p.pitch = -0.80 - 0.20 * up;
            p.lift = 0.16 * hop;
            p.feet[0] += vec3(-0.02, 0.12, 0.66 + 0.06 * hop) * up;
            p.feet[1] += vec3(-0.02, -0.12, 0.66 + 0.06 * hop) * up;
            p.roll = 0.08 * wave(t, 0.75) * up;
            p.tail_yaw = 0.4 * wave(t, 1.5);
            p.mouth = 0.8 * up;
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
