use crate::looks::{Looks, RowKey};
use crate::motion::ffi as k;
use crate::present::Scopes;
use crate::registry::Registration;
use crate::{Entity, Owner, Sim, Tick, View};
use std::rc::Rc;

pub struct Keep {
    pub(crate) stage: fn(&mut Scopes, &Looks, &[(usize, usize)], &Registration),
    pub(crate) publish: fn(&mut Scopes, &Looks),
    pub(crate) moving: fn(&Sim, &View) -> bool,
}
impl Keep {
    pub const DEADLINES: &'static Keep = &Keep {
        stage,
        publish,
        moving,
    };
}
#[cfg(debug_assertions)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeadlineFault {
    OneTickEarly = 1,
    KeptAfterRemoval,
    RereadsEveryRow,
    ReplaysLastBatch,
    KeepsStorage,
    ReadAfterPublication,
    MovesWhilePaused,
    IgnoresOverlay,
}

fn seed(_r: &Registration) -> u32 {
    #[cfg(debug_assertions)]
    return _r.deadline_fault.map_or(0, |f| f as u32);
    #[cfg(not(debug_assertions))]
    0
}
impl Registration {
    #[cfg(debug_assertions)]
    pub fn seed_deadlines(mut self, fault: DeadlineFault) -> Self {
        assert_eq!(
            k::gc_registration_seed_deadlines(fault as u32).unwrap(),
            fault as u32
        );
        self.deadline_fault = Some(fault);
        self
    }
}

// Transfer the batch loan before traversing the frame. A callback panic
// drops that loan on unwind, leaving only the published index.
#[derive(Default)]
pub(crate) struct Deadlines {
    root: Vec<u64>,
    batch: Vec<u64>,
    prior: Vec<u64>,
    // Rust callers borrow an Owner through the end of the read. The K
    // cursor owns the order and lifetime, this cache only backs references.
    #[cfg(debug_assertions)]
    owners: std::cell::OnceCell<Vec<Owner>>,
}
fn read(scopes: &Scopes) -> Option<&Deadlines> {
    scopes.deadlines.as_deref()?.downcast_ref()
}
fn words(scopes: &Scopes) -> &[u64] {
    read(scopes).map_or(&[], |d| &d.root)
}
fn exclusive(scopes: &mut Scopes) -> &mut Deadlines {
    Rc::get_mut(scopes.deadlines.as_mut().unwrap())
        .unwrap()
        .downcast_mut()
        .unwrap()
}
fn stage(scopes: &mut Scopes, looks: &Looks, judging: &[(usize, usize)], r: &Registration) {
    let n = usize::try_from(k::gc_motion_header().unwrap()).unwrap();
    if scopes.deadlines.as_mut().and_then(Rc::get_mut).is_none() {
        let mut d = Deadlines::default();
        if let Some(old) = read(scopes) {
            d.root.resize(
                usize::try_from(k::gc_motion_size(&old.root).unwrap()).unwrap(),
                0,
            );
            assert!(k::gc_motion_copy(&old.root, &mut d.root).unwrap());
        } else {
            d.root.resize(n, 0);
            assert!(k::gc_motion_init(&mut d.root, cfg!(debug_assertions), seed(r)).unwrap());
        }
        scopes.deadlines = Some(Rc::new(d));
    }
    let d = exclusive(scopes);
    let mut b = std::mem::take(&mut d.batch);
    if b.len() < n {
        b.resize(n, 0);
    }
    let request = k::gc_motion_begin(&mut d.root, &mut b, looks.serial()).unwrap();
    assert_ne!(request, 0);
    {
        let d = read(scopes).unwrap();
        let mut send = |source, key: &RowKey, end: Option<Tick>| {
            let (instance, a, c, bytes) = match &key.0 {
                Owner::Entity(e) => (false, e.index, e.generation, &[][..]),
                Owner::Instance { scope, key } => (true, scope.0, scope.1, &key[..]),
            };
            loop {
                let need = k::gc_motion_stage(
                    &d.root,
                    &mut b,
                    source,
                    instance,
                    a,
                    c,
                    bytes,
                    key.1,
                    end.is_some(),
                    end.map_or(0, |t| t.0),
                )
                .unwrap();
                if need == 0 {
                    break;
                }
                assert!(need > 1);
                b.resize(usize::try_from(u32::try_from(need).unwrap()).unwrap(), 0);
            }
        };
        if request == 2 {
            looks.each_row(|key, v| send(0, key, v.until()));
        }
        scopes.each_staged(judging, |key, v| send(1, key, v.until()));
        looks.each_removal(|key| send(2, key, None));
    }
    let d = exclusive(scopes);
    d.batch = b;
    let need =
        usize::try_from(k::gc_motion_seal(&mut d.root, &mut d.batch, &d.prior).unwrap()).unwrap();
    assert_ne!(need, 0);
    if d.root.len() < need {
        d.root.resize(need, 0);
    }
}
fn publish(scopes: &mut Scopes, looks: &Looks) {
    let d = exclusive(scopes);
    #[cfg(debug_assertions)]
    d.owners.take();
    let b = &mut d.batch;
    assert!(k::gc_motion_publish(&mut d.root, b, &d.prior, looks.serial()).unwrap());
    if k::gc_motion_replay(&d.root, b).unwrap() {
        std::mem::swap(b, &mut d.prior);
    }
    let keep = usize::try_from(
        k::gc_motion_retain(&d.root, false, d.root.len().try_into().unwrap()).unwrap(),
    )
    .unwrap();
    if keep < d.root.len() {
        d.root.truncate(keep);
        d.root.shrink_to_fit();
    }
    let keep =
        usize::try_from(k::gc_motion_retain(&d.root, true, b.len().try_into().unwrap()).unwrap())
            .unwrap();
    if keep < b.len() {
        b.truncate(keep);
        b.shrink_to_fit();
    }
}
fn moving(sim: &Sim, view: &View) -> bool {
    let tick = sim.tick().0;
    match k::gc_sim_tracks_moving(
        words(&sim.scopes),
        sim.looks().serial(),
        tick,
        sim.is_paused(),
        1,
        seed(&sim.world.schema.registration),
    )
    .unwrap()
    {
        0 => false,
        1 => true,
        2 => {
            let mut last = None;
            view.looks().each_row(|_, v| {
                let e = v.until().map(|t| t.0);
                if k::gc_motion_view_until(
                    last.is_some(),
                    last.unwrap_or(0),
                    e.is_some(),
                    e.unwrap_or(0),
                )
                .unwrap()
                {
                    last = e
                }
            });
            k::gc_motion_overlay_moving(tick, last.is_some(), last.unwrap_or(0)).unwrap()
        }
        _ => unreachable!(),
    }
}
fn latest(s: &[u64], looks: &Looks) -> Option<Tick> {
    let p = k::gc_sim_looks_until(s, looks.serial()).unwrap();
    (p != 0).then(|| Tick(k::gc_motion_end(s, p).unwrap()))
}
#[cfg(any(test, debug_assertions))]
fn row(s: &[u64], p: u32) -> (RowKey, Tick) {
    let mut f = [0; 6];
    assert!(k::gc_motion_row(s, p, &mut f).unwrap());
    let (a, b) = (u32::try_from(f[1]).unwrap(), u32::try_from(f[2]).unwrap());
    let owner = if f[0] == 0 {
        Owner::Entity(Entity {
            index: a,
            generation: b,
        })
    } else {
        let mut key = vec![0; usize::try_from(f[5]).unwrap()];
        assert!(k::gc_motion_key(s, p, &mut key).unwrap());
        Owner::Instance {
            scope: (a, b),
            key: key.into(),
        }
    };
    ((owner, f[3]), Tick(f[4]))
}
impl Sim {
    pub fn looks_until(&self) -> Option<Tick> {
        latest(words(&self.scopes), self.looks())
    }
    pub fn tracks_moving(&self, view: &View) -> bool {
        self.world
            .schema
            .tracks
            .first()
            .is_some_and(|keep| (keep.moving)(self, view))
    }
    #[cfg(debug_assertions)]
    pub fn deadline_work(&self) -> u64 {
        k::gc_sim_deadline_work(words(&self.scopes)).unwrap()
    }
    #[cfg(debug_assertions)]
    pub fn deadline_storage(&self) -> usize {
        usize::try_from(k::gc_sim_deadline_storage(words(&self.scopes)).unwrap()).unwrap()
    }
    #[cfg(debug_assertions)]
    pub(crate) fn running(&self) -> impl Iterator<Item = (&Owner, u64, Tick)> + '_ {
        let s = words(&self.scopes);
        let mut p = k::gc_sim_looks_until(s, self.looks().serial()).unwrap();
        let (tick, paused) = (self.tick().0, self.is_paused());
        let mut rank = 0;
        std::iter::from_fn(move || {
            if !k::gc_motion_running(s, p, tick, paused).unwrap() {
                return None;
            }
            let owners = read(&self.scopes).unwrap().owners.get_or_init(|| {
                let mut out = Vec::new();
                let mut q = k::gc_motion_seen(s).unwrap();
                while q != 0 {
                    let ((owner, _), _) = row(s, q);
                    out.push(owner);
                    q = k::gc_motion_next(s, q).unwrap();
                }
                out
            });
            let owner = &owners[rank];
            rank += 1;
            let mut fields = [0; 6];
            assert!(k::gc_motion_row(s, p, &mut fields).unwrap());
            let (look, end) = (fields[3], Tick(fields[4]));
            p = k::gc_motion_next(s, p).unwrap();
            Some((owner, look, end))
        })
    }
}
#[cfg(test)]
pub(crate) fn seen(scopes: &Scopes, looks: &Looks) -> (Option<Tick>, Vec<(RowKey, Tick)>) {
    let s = words(scopes);
    let mut rows = Vec::new();
    let mut p = k::gc_motion_seen(s).unwrap();
    while p != 0 {
        rows.push(row(s, p));
        p = k::gc_motion_next(s, p).unwrap();
    }
    (latest(s, looks), rows)
}
