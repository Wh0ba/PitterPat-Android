use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.165, 0.0, 0.300),
            waist: vec3(-0.01, 0.0, 0.375),
            neck: vec3(0.135, 0.0, 0.460),
            atlas: vec3(0.190, 0.0, 0.550),
            jaw: vec3(0.265, 0.0, 0.590),
            vertebrae: [7, 12, 4, 5, 3],
        },
        thorax: [vec3(0.070, 0.0, 0.385), vec3(0.172, 0.182, 0.182)],
        belly: [vec3(-0.050, 0.0, 0.320), vec3(0.182, 0.184, 0.176)],
        rump: [vec3(-0.150, 0.0, 0.265), vec3(0.158, 0.164, 0.158)],
        throat: [0.140, 0.140],
        head: [vec3(0.225, 0.0, 0.680), vec3(0.200, 0.218, 0.212)],
        ear: vec3(0.190, 0.200, 0.690),
        tail_from: vec3(-0.290, 0.0, 0.270),
        tail_to: vec3(-0.330, 0.0, 0.265),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.100, 0.135, 0.450),
            vec3(0.190, 0.150, 0.0),
            [0.45, 1.0, 1.0, 0.24],
            0.90,
            80.0,
            24.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.160, 0.100, 0.260),
            vec3(-0.120, 0.130, 0.0),
            [0.0, 1.0, 0.85, 0.50],
            0.82,
            14.0,
            0.0,
            vec3(1.0, 0.25, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.092, 0.080, 0.074, 0.058],
            paw: vec3(0.068, 0.062, 0.052),
            toes: 0.010,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.106, 0.084, 0.064, 0.056],
            paw: vec3(0.076, 0.062, 0.048),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.375, 0.0, 0.602), vec3(0.092, 0.122, 0.086), Paint::Light, 0.045));
    p.push(ball(JAW, vec3(0.345, 0.0, 0.560), vec3(0.074, 0.088, 0.046), Paint::Light, 0.04));
    cheeks(&mut p, vec3(0.300, 0.172, 0.645), vec3(0.052, 0.088, 0.140), Paint::Accent);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.180, 0.212 * s, 0.752), vec3(0.024, 0.032, 0.036), Paint::Accent, 0.006)
    });
    p.push(ball(HEAD, vec3(0.195, 0.0, 0.868), vec3(0.088, 0.070, 0.066), Paint::Fur, 0.06));
    both(&mut p, [limb(0, LOWER), limb(1, LOWER)], |b, s| {
        cone(
            b,
            [vec3(0.080, 0.160 * s, 0.215), vec3(0.055, 0.165 * s, 0.130)],
            [0.066, 0.026],
            Paint::Fur,
            0.03,
        )
    });
    bare_paws(&mut p, Paint::Dark);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 23.0,
                eye_el: 5.0,
                eye_size: vec2(0.028, 0.034),
                nose_el: -13.0,
                nose_size: vec3(0.0, 0.020, 0.010),
                mouth: Mouth::Smile,
                mouth_el: -24.0,
                cheek: vec2(40.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT],
                lift: 0.085,
                sway: 0.10,
                max_speed: 2.7,
                max_turn: 3.9,
                thrust: 8.5,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.0, floppy: 0.15 },
            voice_hz: 230.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("sunset", [0xF2A074, 0xFBE0CB, 0x8F7078, 0xB87A6C], Pattern::Ape),
    coat("marmalade", [0xF9BD7E, 0xFFEBD3, 0xA58478, 0xC68E70], Pattern::Ape),
    coat("rust", [0xCF8069, 0xF3D3C4, 0x745C68, 0x935A58], Pattern::Ape),
];

const LEAF: Mood = Mood::Trick(0);
const RASPBERRY: Mood = Mood::Trick(1);
const TALL: Mood = Mood::Trick(2);
const THINK: Mood = Mood::Trick(3);
const TOES: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Orangutan",
    ground: "#a9d3a0",
    grip: Grip::Cling,
    den: Den { kind: Kind::Leaves, wide: 0.38 },
    moves: &[
        Move::new(LEAF, "Shelter under a leaf", 5.6).seen(0.35),
        Move::new(RASPBERRY, "Blow a raspberry", 2.4).heard(Sound::Call).seen(0.45),
        Move::new(TALL, "Walk on two legs", 3.8).seen(0.7),
        Move::new(THINK, "Have a think", 4.6).seen(0.4),
        Move::new(TOES, "Hold its toes", 4.2).seen(1.0),
        Move::new(Mood::Play, "Roly-poly", 2.2).heard(Sound::Play).seen(1.35),
        Move::new(Mood::Nap, "Doze off", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Throw its arms up", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn squat() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.72,
        bend_pitch: 0.26,
        neck: 0.15,
        feet: [
            vec3(-0.02, 0.03, 0.0),
            vec3(-0.02, -0.03, 0.0),
            vec3(0.24, 0.05, 0.02),
            vec3(0.24, -0.05, 0.02),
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
            let scratch = sometimes(t, 0.09, 0.75);
            p.feet[0] += vec3(-0.04, 0.12, 0.72 + 0.03 * wave(t, 3.2)) * scratch;
            p.head_roll = 0.08 * wave(t, 0.19) + 0.16 * scratch;
            p.roll = 0.03 * wave(t, 0.23);
        }
        Mood::Nap => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.bend_pitch = 0.35;
            p.head_pitch = 0.28;
            p.feet[0] = vec3(0.12, 0.0, 0.16);
        }
        LEAF => {
            a.posture = squat();
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.6, 5.0, 5.4]);
            p.prop = hold(t, [0.25, 0.55, 5.0, 5.3]);
            p.feet[0] += vec3(-0.02, 0.10, 0.84) * up;
            p.head_pitch = 0.06 * up;
            p.head_roll = 0.05 * wave(t, 0.4) * up;
            p.look = 1.0 - 0.75 * up;
            a.scatter = (up > 0.9 && t.rem_euclid(0.5) < 0.06).then_some(Glyph::Bubble);
            if (2.6..4.6).contains(&t) {
                a.eyes = Eyes::Happy;
            }
        }
        RASPBERRY => {
            a.posture = squat();
            let p = &mut a.posture;
            let gather = hold(t, [0.05, 0.35, 0.45, 0.6]);
            let blow = hold(t, [0.45, 0.6, 1.6, 1.85]);
            p.head_pitch = -0.18 * gather + 0.12 * blow;
            p.head_roll = 0.05 * wave(t, 11.0) * blow;
            p.tongue = 0.28 * blow;
            p.mouth = 0.45 * blow;
            p.look = 1.0 - 0.5 * blow;
            a.eyes = if blow > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        TALL => {
            let p = &mut a.posture;
            let up = hold(t, [0.0, 0.6, 3.1, 3.6]);
            let step = wave(t, 1.3) * up;
            p.pitch = -1.12 * up;
            p.bend_pitch = 0.18 * up;
            p.head_pitch = 0.05 * up;
            p.lift = 0.10 * up;
            p.roll = 0.13 * step;
            p.feet[0] = vec3(-0.22, 0.16, 0.92 + 0.07 * step) * up;
            p.feet[1] = vec3(-0.22, -0.16, 0.92 - 0.07 * step) * up;
            p.feet[2] = vec3(0.10 * up, 0.0, 0.07 * step.max(0.0));
            p.feet[3] = vec3(0.10 * up, 0.0, 0.07 * (-step).max(0.0));
            p.look = 1.0 - 0.5 * up;
            p.mouth = 0.4 * up;
            a.drift = 0.35 * hold(t, [0.7, 0.9, 2.8, 3.1]);
            a.snap = 2.0;
        }
        THINK => {
            a.posture = squat();
            let p = &mut a.posture;
            let on = hold(t, [0.1, 0.6, 4.0, 4.4]);
            let idea = bump(t, 3.3, 4.0);
            p.feet[0] += vec3(0.17, -0.09, 0.44) * on;
            p.head_roll = 0.20 * on * (1.0 - idea);
            p.head_yaw = 0.14 * wave(t, 0.3) * on;
            p.head_pitch = -0.10 * on - 0.12 * idea;
            p.look = 1.0 - on;
            p.mouth = 0.5 * idea;
            p.lift = 0.05 * idea;
            a.eyes = if (1.4..3.2).contains(&t) { Eyes::Asleep } else { Eyes::Open };
        }
        TOES => {
            a.posture = on_back();
            let p = &mut a.posture;
            let rock = wave(t, 0.6);
            p.roll = PI + 0.42 * rock;
            p.bend_pitch = 0.55;
            p.feet[0] = vec3(-0.18, 0.0, 0.18);
            p.feet[1] = vec3(-0.18, 0.0, 0.18);
            p.feet[2] = vec3(0.10, -0.01, 0.10 + 0.02 * rock);
            p.feet[3] = vec3(0.10, 0.01, 0.10 - 0.02 * rock);
            p.mouth = 0.5;
            a.eyes = Eyes::Happy;
        }
        Mood::Play => {
            a.posture = squat();
            let p = &mut a.posture;
            let rolling = hold(t, [0.12, 0.24, 1.15, 1.30]);
            p.pitch = -0.72 + TAU * ramp(t, 0.15, 1.25);
            p.head_pitch = TAU * ramp(t, 0.15, 1.25) + 0.7 * rolling;
            p.bend_pitch = 0.26 + 0.5 * rolling;
            p.lift = 0.10 * rolling;
            p.tuck = rolling;
            p.look = 1.0 - ramp(t, 0.1, 0.2);
            p.roll = 0.16 * wave(t - 1.25, 1.6) * hold(t, [1.25, 1.35, 1.7, 2.2]);
            p.feet = p.feet.map(|f| f.lerp(Vec3::Z * 0.06, rolling));
            a.drift = if (0.15..1.15).contains(&t) { 0.9 } else { 0.0 };
            a.eyes = Eyes::Happy;
            a.snap = 4.0;
        }
        Mood::Hide => {
            plunge(c, a, 0.26);
            a.scatter = (t > 1.02 && t < 1.45).then_some(Glyph::Dust);
        }
        Mood::Emerge => pop_up(c, a),
        _ => {
            a.posture = squat();
            let p = &mut a.posture;
            let sway = wave(t, 1.5);
            let up = hold(t, [0.0, 0.3, 2.4, 2.8]);
            p.pitch = -0.72 - 0.20 * up;
            p.roll = 0.12 * sway * up;
            p.head_roll = -0.16 * sway * up;
            p.feet[0] += vec3(0.0, 0.12, 0.74 + 0.07 * sway) * up;
            p.feet[1] += vec3(0.0, -0.12, 0.74 - 0.07 * sway) * up;
            p.lift = 0.04 * sway.abs() * up;
            p.mouth = 0.7 * up;
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
    }
}
