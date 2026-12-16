use super::{sync_host::host::Session, RenderCounters, RenderFault, Slot};
use crate::poses::{Poses, Scope};
use crate::records::{PoseUse, Store};
use exact_game_core::{
    math::{Pose, Quat, Vec3},
    Entity, Owner, ViewId,
};
use std::cell::RefCell;

pub(super) type NotifyPose =
    fn(&PoseMap, (u32, bool), &Pose, &mut [Slot], &mut RenderCounters, u128);

pub(crate) struct PoseMap(
    RefCell<Session>,
    RefCell<super::registry_host::host::Session>,
);
impl Default for PoseMap {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        let mut registry = super::registry_host::host::Session::new(1).unwrap();
        registry.create(0).unwrap();
        Self(RefCell::new(session), RefCell::new(registry))
    }
}

fn scope_key(scope: Scope) -> u64 {
    scope.map_or(0, |view| 1 + u64::from(view.0))
}

impl PoseMap {
    pub(super) fn register(&mut self, row: crate::rc_native::RcRegistrationState, ordered: bool) {
        assert!(self
            .1
            .get_mut()
            .admit(0, row.renderer, row.owner, row.flags, ordered)
            .unwrap());
    }
    pub(super) fn policy(&self, row: crate::rc_native::RcRegistrationState, field: u32) -> bool {
        self.selector(row.renderer, row.owner, field)
    }
    pub(super) fn selector(&self, renderer: u64, slot: u32, field: u32) -> bool {
        match self
            .1
            .borrow_mut()
            .policy(0, renderer, slot, field)
            .unwrap()
        {
            1 => false,
            2 => true,
            _ => panic!("stale renderer registration"),
        }
    }

    pub(crate) fn used(&self, slot: u32) -> bool {
        let mut header = [0; 3];
        let head = self.0.borrow_mut().headers(0, slot, &mut header).unwrap();
        k::rc_subscription_used(slot, header[2], head != 0).unwrap()
    }
    pub(super) fn set(&mut self, slot: u32, pose: Pose) {
        assert!(self.0.get_mut().set(0, slot, &bits(&pose)).unwrap());
    }
    pub(crate) fn get(&self, slot: u32) -> Pose {
        let mut words = [0; 10];
        assert!(self.0.borrow_mut().get(0, slot, &mut words).unwrap());
        pose_value(words)
    }
    pub(super) fn extent(&self) -> usize {
        self.0.borrow_mut().extent(0).unwrap() as usize
    }
    pub(super) fn clear_entities(&mut self) {
        assert!(self.0.get_mut().clear_entities(0).unwrap());
    }
    pub(super) fn subscribed(&self) -> bool {
        self.0.borrow_mut().subscriptions(0).unwrap() != 0
    }
    pub(super) fn span(&self, producer: u32, scope: Scope, all: bool) -> std::ops::Range<u32> {
        let span = self
            .0
            .borrow_mut()
            .span(0, producer, scope_key(scope), all)
            .unwrap();
        span as u32..(span >> 32) as u32
    }
    pub(super) fn drain(&self, span: std::ops::Range<u32>) {
        assert!(self.0.borrow_mut().drain(0, span.start, span.end).unwrap());
    }
    pub(super) fn moved_owner(&self, index: u32) -> Owner {
        let mut row = [0; 4];
        let mut session = self.0.borrow_mut();
        assert!(session.moved(0, index, &mut row).unwrap());
        let [tag, a, b, len] = row;
        match tag {
            1 => Owner::Entity(Entity {
                index: a,
                generation: b,
            }),
            2 => {
                let mut bytes = vec![0u8; len as usize];
                assert!(session.key(0, index, &mut bytes).unwrap());
                Owner::Instance {
                    scope: (a, b),
                    key: bytes.into(),
                }
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn notify<const SPATIAL: bool>(
        &self,
        (slot, equal): (u32, bool),
        pose: &Pose,
        slots: &mut [Slot],
        counters: &mut RenderCounters,
        faults: u128,
    ) {
        let has = |f: RenderFault| {
            k::rc_fault_active(
                faults as u64,
                (faults >> 64) as u64,
                f as u32,
                cfg!(debug_assertions),
            )
            .unwrap()
        };
        let force = has(RenderFault::BreakNotifiesEveryPose);
        let same = k::rc_sync_filter(equal, force, false).unwrap() == 0;
        let mut header = [0; 3];
        let mut link = self.0.borrow_mut().headers(0, slot, &mut header).unwrap();
        let scan = has(RenderFault::PoseScan);
        let eager = has(RenderFault::EvaluatePoseBeforeLook);
        let request = |s: &Slot| {
            let row = s.registered.header;
            let flags = self
                .1
                .borrow_mut()
                .observer(
                    0,
                    row.renderer,
                    row.owner,
                    cfg!(debug_assertions),
                    scan,
                    eager,
                )
                .unwrap();
            assert_ne!(flags & 32, 0, "stale pose observer");
            flags
        };
        let fire = |s: &mut Slot, c: &mut RenderCounters, scope: Scope, item: u32, flags: u32| {
            let y_only = flags & 1 != 0;
            let old = if k::rc_sync_filter(equal, force, y_only).unwrap() == 2 {
                self.get(slot).translation.y.to_bits()
            } else {
                0
            };
            if !k::rc_notify_order(
                same,
                y_only,
                old,
                pose.translation.y.to_bits(),
                has(RenderFault::PoseOrderEveryMove),
            )
            .unwrap()
            {
                return;
            }
            if flags & 4 != 0 {
                c.producer_pose_probes += 1;
                let scan = flags & 8 != 0;
                let drawn = if scan {
                    s.store.drawn(scope).count() as u64
                } else {
                    0
                };
                c.producer_pose_visits +=
                    k::rc_sync_visits(cfg!(debug_assertions), scan, drawn).unwrap();
            }
            let rule = s.registered.pose_order.filter(|_| flags & 16 != 0);
            s.store.moved(scope, item, pose, rule);
        };
        if k::rc_subscription_used(slot, header[2], false).unwrap() {
            let s = &mut slots[header[0] as usize];
            let flags = request(s);
            fire(s, counters, None, header[1], flags);
        }
        while link != 0 {
            let mut row = [0; 5];
            assert!(self.0.borrow_mut().user(0, link, &mut row).unwrap());
            let [p, sc, kind, item, next] = row;
            let slot = &mut slots[p as usize];
            let scope = sc.checked_sub(1).map(|id| ViewId(id as u32));
            let flags = request(slot);
            let wants = flags & 2 != 0;
            let emit = k::rc_notify_extra(kind == 0, kind == 1, same, wants).unwrap();
            match k::rc_sync_notice(kind as u32, SPATIAL, emit).unwrap() {
                0 => (),
                1 => slot
                    .store
                    .seams
                    .as_mut()
                    .unwrap()
                    .moved_bound(item as u32, pose),
                2 => fire(slot, counters, scope, item as u32, flags),
                3 => {
                    if flags & 4 != 0 {
                        counters.producer_pose_probes += 1;
                    }
                    assert!(self.0.borrow_mut().queue(0, link).unwrap());
                }
                _ => unreachable!(),
            }
            link = next as u32;
        }
    }

    pub(crate) fn update(
        &mut self,
        producer: usize,
        store: &mut Store,
        poses: &Poses,
        counters: &mut RenderCounters,
    ) {
        let producer = u32::try_from(producer).unwrap();
        for (scope, owner, slot, usage, added) in store.owner_changes.drain(..) {
            let mut row = [0; 3];
            let extra = self.0.get_mut().headers(0, slot, &mut row).unwrap() != 0;
            let (kind, item) = match usage {
                PoseUse::Sync => (0, 0),
                PoseUse::Break => (1, 0),
                PoseUse::Order(r) => (2, r),
                PoseUse::Bound(b) => (3, b),
            };
            let used = k::rc_subscription_used(slot, row[2], extra).unwrap();
            let route = k::rc_sync_route(slot, kind, scope.is_some(), added, used).unwrap();
            assert!(route < 4);
            if route & 1 != 0 {
                self.set(slot, poses.latest(slot));
                if cfg!(debug_assertions) {
                    counters.logical_pose_writes += 1;
                }
            }
            if route & 2 != 0 {
                match k::rc_subscription(&mut row, producer, item, added, extra).unwrap() {
                    0 => (),
                    1..=3 => {
                        assert!(self.0.get_mut().commit_inline(0, slot, &row).unwrap());
                        continue;
                    }
                    _ => panic!("pose subscription count overflow"),
                }
            }
            let (instance, hi, lo, key) = match &owner {
                Owner::Entity(e) => (false, e.index, e.generation, &[][..]),
                Owner::Instance { scope: (a, b), key } => (true, *a, *b, key.as_ref()),
            };
            match self
                .0
                .get_mut()
                .change(
                    0,
                    slot,
                    producer,
                    scope_key(scope),
                    instance,
                    hi,
                    lo,
                    key,
                    kind,
                    item,
                    added,
                )
                .unwrap()
            {
                1..=3 => (),
                4 => panic!("add a pose user before removing it"),
                _ => panic!(
                    "pose subscription storage refused with {} key bytes free",
                    self.0.get_mut().remaining(0).unwrap()
                ),
            }
        }
    }
}
