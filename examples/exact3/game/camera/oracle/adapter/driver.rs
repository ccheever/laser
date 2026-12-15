use crate::{abi::ffi, pack::*, refusal};
use exact_game_core::*;
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex};
pub type Words = [u32; 200];
pub type Args = [u32; 50];

#[derive(Clone)]
pub struct Machine {
    pub words: Cell<Words>,
    world: RefCell<Option<WorldInstance>>,
    values: RefCell<Vec<u32>>,
    shared: Option<Arc<Mutex<Words>>>,
}
pub fn command(state: &Words, op: u32, a: &Args, points: &[u32]) -> (u32, Words) {
    let mut dst = [0; 200];
    let status = ffi::cam_call(state, &mut dst, op, a, points).unwrap();
    if status >= 100 {
        refusal::deliver(dst[..7].try_into().unwrap(), a)
    }
    (status, dst)
}
pub fn wide(n: u64) -> [u32; 2] {
    let [a, b, c, d, e, f, g, h] = n.to_le_bytes();
    [
        u32::from_le_bytes([a, b, c, d]),
        u32::from_le_bytes([e, f, g, h]),
    ]
}
pub fn input(a: &mut Args, at: RigTick, previous: Option<Shot>) {
    let r = at.safe;
    a[..6].copy_from_slice(
        &[at.size.width, at.size.height, r.x, r.y, r.width, r.height].map(f32::to_bits),
    );
    a[6..8].copy_from_slice(&wide(at.tick.0));
    a[8] = at.settings.reduced_motion as u32;
    if let Some(s) = previous {
        put(a, Some(s));
        a[33] = s.cut as u32;
        a[34] = s.moving as u32;
    }
}
pub fn put(a: &mut Args, s: Option<Shot>) {
    a[15] = s.is_some() as u32;
    if let Some(s) = s {
        a[16..33].copy_from_slice(&shot(s))
    }
}
impl Machine {
    pub fn from_words(words: Words) -> Self {
        Self {
            words: Cell::new(words),
            world: RefCell::default(),
            values: RefCell::default(),
            shared: None,
        }
    }
    pub fn new(params: &[u32]) -> Self {
        let mut m = Self::from_words([0; 200]);
        m.set(5, params);
        m
    }
    pub fn lens(kind: u32, l: Lens) -> Self {
        Self::new(&[&[kind][..], &lens(l)].concat())
    }
    pub fn set(&mut self, op: u32, params: &[u32]) -> u32 {
        self.set_from(op, params).0
    }
    /// Also returns the state the command started from, after any pull of
    /// shared test motion, as Rust's builders read it.
    pub fn set_from(&mut self, op: u32, params: &[u32]) -> (u32, Words) {
        let mut a = [0; 50];
        a[..params.len()].copy_from_slice(params);
        a[49] = op;
        let mut prior = self.words.get();
        if let Some(shared) = &self.shared {
            if matches!(op, 27..=29) {
                prior = command(&prior, 34, &a, &*shared.lock().unwrap()).1
            }
        }
        let (req, next) = command(&prior, op, &a, &[]);
        if let Some(shared) = &self.shared {
            if matches!(op, 27..=29) {
                *shared.lock().unwrap() = next
            }
        }
        self.words.set(next);
        if req == 23 {
            self.shared = Some(Arc::new(Mutex::new(next)))
        }
        (req, prior)
    }
    pub fn run(
        &self,
        op: u32,
        view: Option<(&Read, &RigTick)>,
        prev: Option<Shot>,
        mut host: impl FnMut(u32, &Words, &mut Args, &mut Vec<u32>),
    ) -> Option<Shot> {
        let mut state = self.words.get();
        let mut a = [0; 50];
        if let Some((_, t)) = view {
            input(&mut a, *t, prev);
            a[14] = 1;
        }
        let mut values = self.values.borrow_mut();
        let mut staged = None::<Vec<u32>>;
        if let Some(shared) = &self.shared {
            if op == 1 || op == 4 {
                state = command(&state, 34, &a, &*shared.lock().unwrap()).1
            }
        }
        loop {
            let (req, next) = command(&state, op, &a, staged.as_deref().unwrap_or(&values));
            state = next;
            if matches!(req, 28 | 29) {
                let w = view.unwrap().0;
                a[9..11].copy_from_slice(&wide(w.revision().0));
                if req == 29 {
                    a[11..13].copy_from_slice(&wide(w.tick().0))
                }
                a[13] = (self.world.borrow().as_ref() == Some(w.world_instance())) as u32;
                a[14] = 0;
                continue;
            }
            if matches!(req, 13 | 14) {
                host(req, &state, &mut a, staged.get_or_insert_with(Vec::new));
                continue;
            }
            if req == 19 {
                host(req, &state, &mut a, &mut values)
            }
            if matches!(req, 0 | 1 | 19) {
                if state[3] == u32::MAX {
                    *self.world.borrow_mut() = Some(view.unwrap().0.world_instance().clone())
                }
                if let Some(batch) = staged {
                    *values = batch
                }
                self.words.set(state);
                if let Some(shared) = &self.shared {
                    if op == 1 || op == 4 {
                        *shared.lock().unwrap() = state
                    }
                }
                return match (req, op) {
                    (_, 4) | (1, _) => None,
                    _ => Some(unpack(&state[183..])),
                };
            }
            host(req, &state, &mut a, &mut values);
        }
    }
}

pub fn target(w: &Read, e: Entity, a: &mut Args) {
    let wp = w.get::<WorldPose>(e);
    a[15] = wp.is_some() as u32;
    if let Some(wp) = wp {
        a[16..19].copy_from_slice(&v(w.admit_world_pose(e, &wp).translation))
    }
}

#[derive(Clone)]
pub struct Child<R> {
    pub rig: R,
    cache: Machine,
}
impl<R: Rig> Child<R> {
    pub fn new(rig: R) -> Self {
        Self {
            rig,
            cache: Machine::new(&[7]),
        }
    }
    pub fn retained(rig: R, cache: Machine) -> Self {
        Self { rig, cache }
    }
    pub fn step(&mut self, w: &Read, t: &RigTick) -> Shot {
        self.cache
            .run(1, Some((w, t)), None, |req, _, a, _| {
                assert_eq!(req, 32);
                put(a, Some(self.rig.step(w, t)))
            })
            .unwrap()
    }
    pub fn project(&self, w: &Read, t: &RigTick) -> Option<Shot> {
        self.cache
            .run(2, Some((w, t)), None, |req, s, a, _| match req {
                26 => put(
                    a,
                    self.rig.reframe(w, t).map(|c| Shot::new(c, false, false)),
                ),
                27 => put(a, Some(self.rig.reframe_shot(w, t, unpack(&s[5..])))),
                _ => unreachable!(),
            })
    }
    pub fn cut(&mut self) {
        self.cache.run(4, None, None, |req, _, _, _| {
            assert_eq!(req, 33);
            self.rig.cut()
        });
    }
}
pub fn children<R: Rig>(
    kids: &mut Vec<Child<R>>,
    req: u32,
    s: &Words,
    a: &mut Args,
    at: Option<(&Read, &RigTick)>,
) {
    let i = s[3] as usize;
    match req {
        16 => {
            let (w, t) = at.unwrap();
            put(a, Some(kids[i].step(w, t)))
        }
        18 => kids[i].cut(),
        19 => kids.truncate(1),
        31 => {
            kids.truncate(1);
            kids[i].cut()
        }
        _ => unreachable!("request {req}"),
    }
}
pub fn project<R: Rig>(
    kids: &[Child<R>],
    req: u32,
    s: &Words,
    a: &mut Args,
    w: &Read,
    t: &RigTick,
) {
    assert_eq!(req, 17);
    put(a, kids[s[3] as usize].project(w, t))
}

// Vec only supplies the requested writable loan. K chooses its length,
// growth and row layout.
#[derive(Default)]
pub struct Batch {
    data: Vec<u32>,
    used: u32,
}
impl Batch {
    pub fn append(&mut self, row: &[u32]) {
        loop {
            let result = ffi::cam_collect(&mut self.data, self.used, row).unwrap();
            assert_ne!(result, u64::MAX, "camera query exceeds the ABI word limit");
            let [used, requested] = wide(result);
            self.used = used;
            if requested == 0 {
                return;
            }
            self.data.resize(requested as usize, 0);
        }
    }
    pub fn finish(mut self) -> Vec<u32> {
        self.data.truncate(self.used as usize);
        self.data
    }
}
