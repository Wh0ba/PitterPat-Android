mod course;
mod es;
mod shelf;

use pitterpat_core::animals::Species;
use pitterpat_core::policy::Policy;
use pitterpat_core::sim::Body;
use shelf::Shelf;

fn main() {
    let (flags, words): (Vec<String>, Vec<String>) =
        std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let keep = flags.iter().any(|f| f == "--keep");
    let who = words.first().map_or("all", String::as_str);
    let generations: usize = words.get(1).and_then(|a| a.parse().ok()).unwrap_or(600);
    let shelf = Shelf::open();
    let picks: Vec<Species> = if who == "all" {
        Species::walkers().collect()
    } else {
        who.split(',').map(|w| Species::from_id(w).unwrap_or_else(|| panic!("unknown animal {w}"))).collect()
    };
    for species in picks {
        let body = Body::new(&species.blueprint());
        let mut curve = String::from("generation,score,distance_error,falls\n");
        let start = std::time::Instant::now();
        let snapshots = [0, generations / 20, generations / 6, generations / 2];
        let best = es::train(&body, generations, species.index() as u64 + 1, |g, policy: &Policy, report| {
            curve.push_str(&format!("{g},{:.4},{:.4},{:.3}\n", report.score, report.tracking, report.falls));
            if g % 100 == 0 || g + 1 == generations {
                println!("{:9} {g:4}  {report}  {:.0?}", species.id(), start.elapsed());
            }
            if let Some(stage) = snapshots.iter().position(|s| *s == g) {
                shelf.stage(species, stage, policy);
            }
        });
        shelf.finish(species, &best, &curve);
        if keep {
            println!("{:9} {}", species.id(), shelf.keep(species, &body));
        }
    }
}
