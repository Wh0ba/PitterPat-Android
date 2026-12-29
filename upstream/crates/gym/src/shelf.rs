use crate::course::{Report, run};
use pitterpat_core::animals::Species;
use pitterpat_core::policy::Policy;
use pitterpat_core::sim::Body;
use std::path::PathBuf;

const STAGES: usize = 4;
const EXAMS: u64 = 64;
const UNSEEN: u64 = 0x5EED_CAFE;

pub struct Shelf {
    fresh: PathBuf,
    kept: PathBuf,
}

impl Shelf {
    pub fn open() -> Shelf {
        let shelf = Shelf { fresh: PathBuf::from("target/gaits"), kept: PathBuf::from("assets/gaits") };
        assert!(shelf.kept.is_dir(), "run it from the top of the repo");
        std::fs::create_dir_all(&shelf.fresh).expect("a folder for new gaits");
        shelf
    }

    pub fn stage(&self, species: Species, stage: usize, policy: &Policy) {
        std::fs::write(self.fresh.join(stage_name(species, stage)), policy.encode()).expect("snapshot saved");
    }

    pub fn finish(&self, species: Species, policy: &Policy, curve: &str) {
        std::fs::write(self.fresh.join(name(species)), policy.encode()).expect("gait saved");
        std::fs::write(self.fresh.join(format!("{}.csv", species.id())), curve).expect("curve saved");
    }

    pub fn keep(&self, species: Species, body: &Body) -> String {
        let exam = |folder: &PathBuf| {
            let bytes = std::fs::read(folder.join(name(species))).ok()?;
            Policy::decode(&bytes).map(|p| Report::mean((0..EXAMS).map(|i| run(body, &p, UNSEEN + i))))
        };
        let new = exam(&self.fresh).expect("a gait that was just trained");
        let old = exam(&self.kept);
        if !worth_keeping(old, new) {
            return format!("not kept, the stored gait is better: {} against {}", old.unwrap_or(new), new);
        }
        let files = (0..STAGES).map(|i| stage_name(species, i)).chain([name(species)]);
        for file in files {
            std::fs::copy(self.fresh.join(&file), self.kept.join(&file)).expect("gait copied");
        }
        format!("kept: {new}")
    }
}

fn name(species: Species) -> String {
    format!("{}.gait", species.id())
}

fn stage_name(species: Species, stage: usize) -> String {
    format!("{}.stage{stage}.gait", species.id())
}

fn worth_keeping(old: Option<Report>, new: Report) -> bool {
    old.is_none_or(|old| new.score > old.score && new.falls <= old.falls + 0.02)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worse_gait_never_replaces_a_better_one() {
        let good = Report { score: 2.0, ..Report::default() };
        let worse = Report { score: 1.9, ..Report::default() };
        let clumsy = Report { score: 2.1, falls: 0.2, ..Report::default() };
        assert!(!worth_keeping(Some(good), worse));
        assert!(!worth_keeping(Some(good), clumsy));
        assert!(worth_keeping(Some(worse), good));
        assert!(worth_keeping(None, worse));
    }
}
