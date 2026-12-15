use crate::*;
use core::{
    borrow::Borrow,
    cell::RefCell,
    mem,
    ops::{Deref, DerefMut},
};
use jobs_k::ffi as k;

#[derive(Default)]
struct Directory {
    header: [u64; 7],
    links: Vec<u64>,
}
impl Directory {
    fn apply(&mut self) {
        self.links[self.header[5] as usize] = self.header[6];
        self.links[0] = 0;
    }
    fn access(&self, slot: u64) -> bool {
        k::la_jobs_access(slot, self.links[slot as usize]).unwrap()
    }
}

#[must_use]
pub struct LayoutReleases<T: LayoutTree = SimpleTree> {
    links: RefCell<Directory>,
    values: RefCell<Vec<Option<Box<LayoutJob<T>>>>>,
    active: RefCell<Option<Box<LayoutJob<T>>>>,
}
impl<T: LayoutTree> Default for LayoutReleases<T> {
    fn default() -> Self {
        Self {
            links: RefCell::new(Directory {
                header: [0; 7],
                links: vec![0],
            }),
            values: Default::default(),
            active: Default::default(),
        }
    }
}
pub type LayoutSession<T = SimpleTree> = LiveJob<T, LayoutReleases<T>>;
pub struct LiveJob<T: LayoutTree, O: Borrow<LayoutReleases<T>>> {
    job: Option<Box<LayoutJob<T>>>,
    slot: u64,
    owned: bool,
    owner: O,
}

impl<T: LayoutTree> LayoutReleases<T> {
    pub fn job(
        &self,
        session: u64,
        generation: u64,
        tree: T,
        registry: SolverRegistry,
    ) -> LiveJob<T, &Self> {
        LiveJob::new(self, session, generation, tree, registry, false)
    }
    pub fn into_job(
        self,
        session: u64,
        generation: u64,
        tree: T,
        registry: SolverRegistry,
    ) -> LayoutSession<T> {
        LiveJob::new(self, session, generation, tree, registry, true)
    }
    pub fn step(&self, budget: &mut Budget) -> bool {
        self.drive(budget, false)
    }
    fn drive(&self, budget: &mut Budget, shutdown: bool) -> bool {
        let mut active = self.active.borrow_mut();
        let mut b = [budget.remaining, budget.spent];
        let mut cursor = 0;
        let mut reply = false;
        loop {
            let slot = {
                let mut d = self.links.borrow_mut();
                let next = d.links[d.header[0] as usize];
                cursor =
                    k::la_jobs_poll_release(&mut d.header, next, &mut b, shutdown, cursor, reply)
                        .unwrap();
                d.apply();
                d.header[2] as usize
            };
            [budget.remaining, budget.spent] = [b[0], b[1]];
            reply = match cursor & 255 {
                25 => return true,
                26 => return false,
                24 => {
                    *active = self.values.borrow_mut()[slot].take();
                    false
                }
                23 => {
                    *active = None;
                    false
                }
                action => {
                    let job = active.as_mut().unwrap();
                    let s = &mut job.state;
                    let arena = &s.arena;
                    match action {
                        1 => {
                            job.cancel();
                            false
                        }
                        2 => {
                            if let Some(w) = s.spare_work.take() {
                                s.retire(w)
                            }
                            false
                        }
                        3 => {
                            s.bookmarks.clear(arena);
                            false
                        }
                        4 => {
                            if let Some(root) = s.accepted.take() {
                                arena.release(root)
                            }
                            false
                        }
                        5 => {
                            if let Some(sh) = s.shaping.take() {
                                sh.close(arena)
                            }
                            false
                        }
                        6 => {
                            s.inline_cache.close(arena);
                            false
                        }
                        7 => {
                            mem::take(&mut s.txn.isolated).retire(arena);
                            false
                        }
                        8 => {
                            s.txn.reclaim_marks(arena);
                            false
                        }
                        9 => {
                            s.txn.abandon_removal();
                            false
                        }
                        10 => s.drain_releases(k::la_jobs_release_limit().unwrap() as usize) != 0,
                        11 => s.txn.undo.pop().map(|x| x.release(arena)).is_some(),
                        12 => s.txn.retiring.pop().map(|x| x.release(arena)).is_some(),
                        13 => s
                            .accepted_roots
                            .pop()
                            .map(|(sp, _, f)| {
                                arena.release_space(sp);
                                arena.release(f)
                            })
                            .is_some(),
                        14 => s
                            .patched_live
                            .pop()
                            .map(|(f, _)| arena.release(f))
                            .is_some(),
                        15 => s.patched_above.pop().is_some(),
                        16 => s.txn.dirty.pop().is_some(),
                        17 => s.caches.pop().is_some(),
                        18 => arena.retire_column_record(),
                        19 => arena.retire_natural_flag(),
                        20 => job.tree.retire_slot(),
                        21 => job.writes.pop_front().is_some(),
                        22 => arena.release_queue().is_empty(),
                        _ => unreachable!(),
                    }
                }
            };
        }
    }
}
impl<T: LayoutTree> Drop for LayoutReleases<T> {
    fn drop(&mut self) {
        assert!(self.drive(&mut Budget::new(0), true));
    }
}
impl<T: LayoutTree, O: Borrow<LayoutReleases<T>>> LiveJob<T, O> {
    fn new(
        owner: O,
        session: u64,
        generation: u64,
        tree: T,
        registry: SolverRegistry,
        owned: bool,
    ) -> Self {
        let job = Some(Box::new(LayoutJob::new(
            session, generation, tree, registry,
        )));
        let slot = {
            let r = owner.borrow();
            let mut links = r.links.borrow_mut();
            let mut v = r.values.borrow_mut();
            loop {
                let next = links.links[links.header[3] as usize];
                let capacity = (links.links.len() - 1) as u64;
                let slot = k::la_jobs_open(&mut links.header, next, capacity).unwrap();
                if slot != 0 {
                    links.apply();
                    break slot;
                }
                let size = usize::try_from(k::la_jobs_capacity(capacity).unwrap()).unwrap();
                links.links.resize(size + 1, 0);
                v.resize_with(size + 1, || None);
            }
        };
        Self {
            job,
            slot,
            owner,
            owned,
        }
    }
    fn handoff(&mut self, retire: bool) {
        if let Some(job) = self.job.take() {
            let r = self.owner.borrow();
            let mut d = r.links.borrow_mut();
            let slot = self.slot;
            let link = d.links[slot as usize];
            assert!(k::la_jobs_close(&mut d.header, slot, link, self.owned, retire).unwrap());
            d.apply();
            d.links[slot as usize] = 0;
            r.values.borrow_mut()[slot as usize] = Some(job);
        }
    }
    pub fn releases(&self) -> &LayoutReleases<T> {
        assert!(self.owner.borrow().links.borrow().access(self.slot));
        self.owner.borrow()
    }
}
impl<T: LayoutTree> LayoutSession<T> {
    pub fn retire(mut self) -> LayoutReleases<T> {
        self.handoff(true);
        mem::take(&mut self.owner)
    }
}
impl<T: LayoutTree, O: Borrow<LayoutReleases<T>>> Deref for LiveJob<T, O> {
    type Target = LayoutJob<T>;
    fn deref(&self) -> &Self::Target {
        assert!(self.owner.borrow().links.borrow().access(self.slot));
        self.job.as_deref().unwrap()
    }
}
impl<T: LayoutTree, O: Borrow<LayoutReleases<T>>> DerefMut for LiveJob<T, O> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        assert!(self.owner.borrow().links.borrow().access(self.slot));
        self.job.as_deref_mut().unwrap()
    }
}
impl<T: LayoutTree, O: Borrow<LayoutReleases<T>>> Drop for LiveJob<T, O> {
    fn drop(&mut self) {
        self.handoff(false)
    }
}

#[cfg(test)]
impl<T: LayoutTree> LayoutReleases<T> {
    pub(crate) fn jobs_storage(&self) -> (u64, usize) {
        let d = self.links.borrow();
        (d.header[4], d.links.len())
    }
}
