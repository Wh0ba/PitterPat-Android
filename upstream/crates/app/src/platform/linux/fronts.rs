#[derive(Clone, Debug)]
struct Front<Id> {
    id: Id,
    outputs: Vec<Id>,
    full: bool,
    active: bool,
    away: bool,
    raised: u64,
}

#[derive(Clone, Debug)]
pub struct Fronts<Id> {
    list: Vec<Front<Id>>,
    clock: u64,
}

impl<Id> Default for Fronts<Id> {
    fn default() -> Self {
        Fronts { list: Vec::new(), clock: 0 }
    }
}

impl<Id: PartialEq> Fronts<Id> {
    pub fn open(&mut self, id: Id) {
        self.list.push(Front { id, outputs: Vec::new(), full: false, active: false, away: false, raised: 0 });
    }

    pub fn close(&mut self, id: &Id) {
        self.list.retain(|f| f.id != *id);
    }

    pub fn enter(&mut self, id: &Id, output: Id) {
        if let Some(f) = self.find(id) {
            f.outputs.push(output);
        }
    }

    pub fn leave(&mut self, id: &Id, output: &Id) {
        if let Some(f) = self.find(id) {
            f.outputs.retain(|o| o != output);
        }
    }

    pub fn change(&mut self, id: &Id, state: &[u8]) {
        const MINIMISED: u32 = 1;
        const ACTIVATED: u32 = 2;
        const FULL_SCREEN: u32 = 3;
        let has = |what: u32| state.as_chunks().0.contains(&what.to_ne_bytes());
        self.clock += 1;
        let clock = self.clock;
        if let Some(f) = self.find(id) {
            let (full, active) = (has(FULL_SCREEN), has(ACTIVATED));
            if (full && !f.full) || (active && !f.active) {
                f.raised = clock;
            }
            (f.full, f.active, f.away) = (full, active, has(MINIMISED));
        }
    }

    pub fn cover(&self, output: &Id) -> bool {
        self.list.iter().any(|f| f.active)
            && self
                .list
                .iter()
                .filter(|f| !f.away && f.outputs.contains(output))
                .max_by_key(|f| (f.raised, f.full))
                .is_some_and(|f| f.full)
    }

    fn find(&mut self, id: &Id) -> Option<&mut Front<Id>> {
        self.list.iter_mut().find(|f| f.id == *id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: u32 = 100;
    const RIGHT: u32 = 101;

    fn states(list: &[u32]) -> Vec<u8> {
        list.iter().flat_map(|s| s.to_ne_bytes()).collect()
    }

    fn film_and_editor() -> Fronts<u32> {
        let mut f = Fronts::default();
        for (id, output) in [(1, LEFT), (2, RIGHT)] {
            f.open(id);
            f.enter(&id, output);
        }
        f.change(&2, &states(&[0, 2]));
        f.change(&1, &states(&[3, 2]));
        f.change(&2, &states(&[0]));
        f
    }

    #[test]
    fn only_the_screen_with_the_film_is_covered() {
        let f = film_and_editor();
        assert!(f.cover(&LEFT));
        assert!(!f.cover(&RIGHT));
    }

    #[test]
    fn working_on_the_other_screen_leaves_the_film_alone() {
        let mut f = film_and_editor();
        f.change(&1, &states(&[3]));
        f.change(&2, &states(&[2]));
        assert!(f.cover(&LEFT));
    }

    #[test]
    fn a_window_brought_in_front_or_an_empty_workspace_uncovers_it() {
        let mut f = film_and_editor();
        f.open(3);
        f.enter(&3, LEFT);
        f.change(&1, &states(&[3]));
        assert!(!f.cover(&LEFT));
        f.change(&3, &states(&[2]));
        assert!(!f.cover(&LEFT));
        f.close(&3);
        f.change(&1, &states(&[3, 2]));
        assert!(f.cover(&LEFT));
        f.change(&1, &states(&[3, 1]));
        assert!(!f.cover(&LEFT));
    }
}
