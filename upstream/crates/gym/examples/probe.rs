use pitterpat_core::animals::Species;
use pitterpat_core::glam::Vec3;
use pitterpat_core::policy::Policy;
use pitterpat_core::sim::{Body, Command, Sim};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let species = Species::from_id(&args[1]).expect("an animal");
    let pace: f32 = args[2].parse().expect("a pace from 0 to 1");
    let folder = args.get(3).map_or("target/gaits", String::as_str);
    let bytes = std::fs::read(format!("{folder}/{}.gait", species.id())).unwrap_or_default();
    let policy = Policy::decode(&bytes).unwrap_or_else(Policy::zero);
    let body = Body::new(&species.blueprint());
    let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
    let goal = Command { forward: pace * body.gait.max_speed, turn: 0.0 };
    for i in 0..180 {
        sim.steer(&body, goal);
        sim.step(&body, &policy);
        if i >= args.get(4).and_then(|a| a.parse().ok()).unwrap_or(120) {
            let rhythm = sim.rhythm(&body);
            let feet: String = body
                .legs()
                .map(|leg| {
                    let wanted = body.beat(leg, sim.phase, &rhythm) < body.duty(leg, &rhythm);
                    match (wanted, sim.contact[leg] > 0.0) {
                        (true, true) => '#',
                        (true, false) => 'o',
                        (false, true) => 'x',
                        (false, false) => '.',
                    }
                })
                .collect();
            println!(
                "{i:3} {feet} gear {:.1} rest {:.2} phase {:.2} rise {:+.2} speed {:.2} climb {:+.2} pitch {:+.2} arch {:+.2}",
                sim.gear,
                sim.rest,
                sim.phase,
                sim.position.z - body.stand,
                sim.velocity.x,
                sim.velocity.z,
                (sim.rotation * Vec3::X).z,
                sim.spine.x
            );
        }
        if sim.fallen(&body) {
            println!("fell at {i}");
            break;
        }
    }
}
