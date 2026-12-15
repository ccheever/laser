use crate::{ffi, Refusal, Session};
use exact_game_core::publish::PublicationChange;
use exact_game_core::{Lifetime, Publish, Sim};
mod work;
#[derive(Default)]
struct Names {
    words: Vec<u64>,
    bytes: Vec<u8>,
}
impl Names {
    fn request(&mut self, op: u32, name: &str, value: usize) -> Option<usize> {
        if self.words.is_empty() {
            self.words.resize(6, 0);
        }
        loop {
            match ffi::gc_looks_name_op(
                &mut self.words,
                &mut self.bytes,
                name.as_bytes(),
                op,
                value as u64,
            )
            .unwrap()
            {
                0 => return None,
                1 => return Some(self.words[5].try_into().unwrap()),
                2 => {
                    let n = ffi::gc_publish_names_reserve(
                        self.words[0].try_into().unwrap(),
                        1,
                        self.words[4] == 2,
                    )
                    .unwrap();
                    assert_ne!(n, 0);
                    self.words.resize(self.words.len().max(n as usize), 0);
                    self.bytes.resize(
                        self.bytes.len().max(
                            usize::try_from(self.words[1])
                                .unwrap()
                                .checked_add(name.len())
                                .unwrap(),
                        ),
                        0,
                    );
                }
                _ => panic!("publication table rejected a trusted name"),
            }
        }
    }
    #[cfg(all(test, debug_assertions))]
    fn seed_linear_search(&mut self) {
        self.request(4, "", 0);
    }
    #[cfg(all(test, debug_assertions))]
    fn seed_withdrawal_rebuild(&mut self) {
        self.request(5, "", 0);
    }
    #[cfg(debug_assertions)]
    fn work(&self) -> [u64; 2] {
        [0, 1].map(|i| ffi::gc_publish_names_work(&self.words, i).unwrap())
    }
}
#[derive(Default)]
pub struct PublicationReader {
    history: Option<Lifetime>,
    serial: u64,
    reset: u64,
    epoch: u64,
    snapshot: bool,
    values: Vec<Publish>,
    names: Names,
    work: work::Work,
}
impl PublicationReader {
    fn accept(
        &mut self,
        change: &PublicationChange,
        reset: bool,
        each: &mut dyn FnMut(&PublicationChange),
    ) {
        self.work.accept();
        let value = change.value();
        let name = change.name();
        let index = self
            .names
            .request(if value.is_some() { 0 } else { 2 }, name, 0);
        let changed = match (value, index) {
            (Some(v), Some(i)) => {
                let old = &self.values[i];
                ffi::gs_changed(reset, old.born(), v.born(), old.bytes(), v.bytes()).unwrap()
            }
            _ => false,
        };
        let at = index.unwrap_or_default();
        let action = ffi::gs_publication_edit(
            value.is_some(),
            index.is_some(),
            changed,
            at.try_into().unwrap(),
            self.values.len().try_into().unwrap(),
        )
        .unwrap();
        match action {
            0 => return,
            1 => {
                self.names.request(1, name, self.values.len());
                self.values.push(value.unwrap().clone());
            }
            2 => self.values[at] = value.unwrap().clone(),
            3 => {
                self.values.pop().unwrap();
            }
            4 => {
                self.values.swap_remove(at);
                self.names.request(1, self.values[at].name(), at);
            }
            _ => unreachable!(),
        }
        self.work.callback();
        each(change);
    }
    fn open(&mut self, sim: &Sim) -> ffi::GsPublications {
        let lifetime = sim.lifetime();
        let p = ffi::gs_publication_open(
            self.epoch,
            self.serial,
            self.reset,
            sim.looks().reset_serial(),
            self.history.as_ref() != Some(lifetime),
            self.snapshot,
        )
        .unwrap();
        if p.effect == 1 {
            self.work.new_lifetime();
            self.history = Some(lifetime.clone());
        }
        self.epoch = p.epoch;
        self.reset = p.reset;
        self.snapshot = p.snapshot != 0;
        p
    }
    fn history(&mut self, sim: &Sim) -> u64 {
        self.open(sim).epoch
    }
    fn take(&mut self, sim: &Sim, each: &mut dyn FnMut(&PublicationChange)) {
        let looks = sim.looks();
        let mut p = self.open(sim);
        let over = p.snapshot == 0 && looks.starts_over(p.serial);
        let mut present = false;
        loop {
            match ffi::gs_publication_scan(
                &mut p,
                self.values.len().try_into().unwrap(),
                over,
                present,
            )
            .unwrap()
            {
                2 => {
                    let name = self.values[p.at as usize].name();
                    self.work.accept();
                    present = looks.has_publication(name);
                    if !present {
                        self.accept(&PublicationChange::withdrawn(name), false, each);
                    }
                }
                3 => {
                    for v in looks.publications() {
                        self.accept(&PublicationChange::stated(v.clone()), p.snapshot != 0, each);
                    }
                    break;
                }
                4 => {
                    for change in looks.publication_changes(p.serial) {
                        self.work.lookup();
                        let name = change.name();
                        let row = looks.publication(name).map_or_else(
                            || PublicationChange::withdrawn(name),
                            |v| PublicationChange::stated(v.clone()),
                        );
                        self.accept(&row, false, each);
                    }
                    break;
                }
                _ => unreachable!(),
            }
        }
        assert!(ffi::gs_publication_close(&mut p, looks.serial()).unwrap());
        self.serial = p.serial;
        self.snapshot = p.snapshot != 0;
        self.work.observe(looks);
    }
    #[cfg(debug_assertions)]
    pub fn retained(&self) -> (usize, usize) {
        let sizes: Vec<u64> = self.values.iter().map(|p| p.bytes().len() as u64).collect();
        (
            sizes.len(),
            ffi::gs_retained(&sizes).unwrap().try_into().unwrap(),
        )
    }
}
