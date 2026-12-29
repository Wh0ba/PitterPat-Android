use pitterpat_core::glam::{Vec3, vec3};
use pitterpat_core::policy::Policy;
use pitterpat_core::sim::{Body, Command, Conditions, POLICY_HZ, Sim};

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    pub fn normal(&mut self) -> f32 {
        let r = (-2.0 * self.unit().max(1e-7).ln()).sqrt();
        r * (std::f32::consts::TAU * self.unit()).cos()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub score: f32,
    pub tracking: f32,
    pub falls: f32,
    pub in_step: f32,
    pub height: f32,
}

impl Report {
    pub fn mean(of: impl IntoIterator<Item = Report>) -> Report {
        let mut sum = Report::default();
        let mut n = 0.0;
        for r in of {
            n += 1.0;
            sum.score += r.score;
            sum.tracking += r.tracking;
            sum.falls += r.falls;
            sum.in_step += r.in_step;
            sum.height = sum.height.max(r.height);
        }
        Report {
            score: sum.score / n,
            tracking: sum.tracking / n,
            falls: sum.falls / n,
            in_step: sum.in_step / n,
            height: sum.height,
        }
    }
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "score {:.3}  speed error {:.3}  in step {:.0}%  highest {:.2}  falls {:.0}%",
            self.score,
            self.tracking,
            self.in_step * 100.0,
            self.height,
            self.falls * 100.0
        )
    }
}

const SECONDS: f32 = 7.0;

pub fn run(body: &Body, policy: &Policy, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut sim = Sim::new(body, Vec3::ZERO, rng.range(-3.0, 3.0));
    sim.conditions = Conditions { friction: rng.range(0.7, 1.3), mass: rng.range(0.85, 1.15) };
    sim.phase = rng.unit();
    let g = body.gait;
    let steps = (SECONDS * POLICY_HZ) as usize;
    let (mut until_command, mut until_push) = (0usize, rng.range(40.0, 160.0) as usize);
    let mut goal = Command::default();
    let mut total = 0.0;
    let (mut error, mut in_step, mut height) = (0.0, 0.0, 0.0f32);
    let mut last = sim.action;
    let mut alive = 0;
    for _ in 0..steps {
        if until_command == 0 {
            until_command = rng.range(50.0, 130.0) as usize;
            let roll = rng.unit();
            goal.forward = if roll < 0.28 { 0.0 } else { g.max_speed * rng.range(0.12, 1.0) };
            goal.turn = if roll > 0.2 && rng.unit() < 0.35 { 0.0 } else { g.max_turn * rng.range(-0.9, 0.9) };
            if goal.forward > g.max_speed * 0.6 {
                goal.turn *= 0.5;
            }
        }
        until_command -= 1;
        if until_push == 0 {
            until_push = rng.range(80.0, 220.0) as usize;
            sim.velocity += vec3(rng.range(-0.8, 0.8), rng.range(-0.8, 0.8), 0.0);
        }
        until_push -= 1;
        sim.steer(body, goal);
        sim.step(body, policy);
        if sim.fallen(body) {
            break;
        }
        alive += 1;
        let step = reward(body, &sim, &last);
        total += step.reward;
        error += step.error;
        in_step += step.schedule;
        height = height.max(sim.position.z - body.stand);
        last = sim.action;
    }
    Report {
        score: total / steps as f32,
        tracking: error / alive.max(1) as f32,
        falls: if alive < steps { 1.0 } else { 0.0 },
        in_step: in_step / alive.max(1) as f32,
        height,
    }
}

struct Step {
    reward: f32,
    error: f32,
    schedule: f32,
}

fn reward(body: &Body, sim: &Sim, last: &[f32]) -> Step {
    let heading = pitterpat_core::glam::Quat::from_rotation_z(-sim.heading());
    let v = heading * sim.velocity;
    let g = body.gait;
    let off = ((v.x - sim.drive.forward).powi(2) + v.y * v.y).sqrt();
    let turn_off = sim.spin.z - sim.drive.turn;
    let rhythm = sim.rhythm(body);
    let legs = body.legs().len() as f32;
    let in_step = |leg: usize| {
        let beat = body.beat(leg, sim.phase, &rhythm);
        let duty = body.duty(leg, &rhythm);
        let down = beat < duty || rhythm.moving < 0.3;
        let margin = (beat - duty).abs().min(beat).min(1.0 - beat);
        if down == (sim.contact[leg] > 0.0) {
            1.0
        } else if margin < 0.06 {
            0.5
        } else {
            0.0
        }
    };
    let schedule = body.legs().map(in_step).sum::<f32>() / legs;
    let flying = body.legs().all(|leg| body.beat(leg, sim.phase, &rhythm) >= body.duty(leg, &rhythm));
    let airborne = body.legs().all(|leg| sim.contact[leg] == 0.0);
    let leap = if flying && airborne { rhythm.bounce * rhythm.moving } else { 0.0 };
    let lean = {
        let left = sim.rotation * Vec3::Y;
        left.z + g.sway * (sim.phase * std::f32::consts::TAU).sin() * rhythm.moving
    };
    let twitch: f32 = sim.action.iter().zip(last).map(|(a, b)| (a - b) * (a - b)).sum();
    let strain: f32 = sim.action.iter().map(|a| a * a).sum();
    let wobble = sim.spin.truncate().length_squared();
    let nose = (sim.rotation * Vec3::X).z - rhythm.nose(sim.phase);
    let height = (sim.position.z - body.stand) / body.stand;
    let r = 0.6 * (-off * off * 1.2).exp()
        + 0.3 * (-off * 0.9).exp()
        + 0.3 * (-turn_off * turn_off * 0.5).exp()
        + 0.4 * (-turn_off.abs() * 0.5).exp()
        + 0.25 * sim.upright()
        + 1.40 * schedule * schedule
        + 1.20 * leap
        + 0.40 * (-nose * nose * 40.0).exp()
        - 1.2 * (lean * lean).min(0.5)
        - 0.30 * (1.0 - rhythm.bounce) * height.abs().min(1.0)
        - 0.05 * (1.0 - 0.95 * rhythm.bounce) * sim.velocity.z.powi(2).min(4.0)
        - 0.010 * wobble.min(20.0)
        - 0.10 * sim.slip.min(4.0)
        - 0.03 * strain
        - 0.35 * twitch.min(2.0);
    Step { reward: r, error: off, schedule }
}
