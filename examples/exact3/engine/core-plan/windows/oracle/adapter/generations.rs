use super::mount_abi::host::Session as Machine;
use super::*;

fn word(node: SlotId) -> u64 {
    (u64::from(node.generation) << 32) | u64::from(node.slot)
}
fn slot(v: u64) -> SlotId {
    SlotId {
        slot: v as u32,
        generation: (v >> 32) as u32,
    }
}
fn machine() -> Machine {
    let mut m = Machine::new(1).unwrap();
    m.create(0).unwrap();
    m
}

// Child loans are returned in the order supplied by the core collection.
// Keep the common path on the stack even in the allocation-counting test.
fn children<T>(turn: &Turn<'_>, owner: u64, send: impl FnOnce(&[u64]) -> T) -> T {
    let Some(collection) = turn.collection(slot(owner)) else {
        return send(&[]);
    };
    let mut local = [0; 32];
    let mut iter = collection.iter();
    for i in 0..local.len() {
        let Some(c) = iter.next() else {
            return send(&local[..i]);
        };
        local[i] = word(c);
    }
    let mut large = local.to_vec();
    large.extend(iter.map(word));
    send(&large)
}

pub(super) struct Walk(Machine);
impl Default for Walk {
    fn default() -> Self {
        Self(machine())
    }
}
impl Walk {
    pub(super) fn subtree<'a, 's>(
        &'a mut self,
        turn: &'a Turn<'s>,
        root: SlotId,
    ) -> impl Iterator<Item = SlotId> + use<'a, 's> {
        let mut node = [0];
        let mut status = self.0.walk(0, true, word(root), &[], &mut node).unwrap();
        core::iter::from_fn(move || {
            if status == 0 {
                return None;
            }
            assert_eq!(status, 1);
            let current = node[0];
            status = children(turn, current, |loan| {
                self.0.walk(0, false, 0, loan, &mut node).unwrap()
            });
            Some(slot(current))
        })
    }
}

pub(in crate::state) struct Live(RefCell<Machine>);
impl Default for Live {
    fn default() -> Self {
        Self(RefCell::new(machine()))
    }
}
impl Live {
    pub(in crate::state) fn get(&self, id: &SlotId) -> Option<u32> {
        core::num::NonZeroU32::new(self.0.borrow_mut().generation(0, word(*id)).unwrap())
            .map(|x| x.get())
    }
    fn visit(&self, mut f: impl FnMut(bool, u64, u32)) {
        let mut src = self.0.borrow_mut();
        let size = src.size(0).unwrap();
        let count = (size >> 32) as u32;
        for i in 0..count.checked_add(size as u32).unwrap() {
            let mut e = [0; 2];
            assert!(src.read(0, i, &mut e).unwrap());
            f(i < count, e[0], e[1] as u32);
        }
    }
    #[cfg(test)]
    fn snapshot(&self) -> (BTreeMap<SlotId, u32>, Vec<u32>) {
        let mut map = BTreeMap::new();
        let mut stack = Vec::new();
        self.visit(|active, id, n| {
            if active {
                map.insert(slot(id), n);
            } else {
                stack.push(n)
            }
        });
        (map, stack)
    }
}
impl Clone for Live {
    fn clone(&self) -> Self {
        let mut fresh = machine();
        self.visit(|active, id, n| assert!(fresh.restore(0, active, id, n).unwrap()));
        Self(RefCell::new(fresh))
    }
}
#[cfg(test)]
impl PartialEq for Live {
    fn eq(&self, other: &Self) -> bool {
        self.snapshot() == other.snapshot()
    }
}
#[cfg(test)]
impl core::fmt::Debug for Live {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.snapshot().fmt(f)
    }
}
#[derive(Default, Clone)]
pub(in crate::state) struct Installed {
    pub(in crate::state) live: Live,
}
impl Installed {
    pub(super) fn keep_or_take(&mut self, node: SlotId) {
        assert!(self.live.0.get_mut().keep(0, word(node), true).unwrap());
    }
    pub(super) fn exchange(
        &mut self,
        mounted: &[Mounted],
        retired: &[SlotId],
        _: &mut Walk,
        turn: &Turn<'_>,
    ) {
        let mut roots = Vec::with_capacity(2 * mounted.len());
        for m in mounted {
            roots.extend([
                u64::from(matches!(m.child, Child::Space(..))),
                word(m.slot.unwrap()),
            ]);
        }
        let removed: Vec<_> = retired.iter().copied().map(word).collect();
        let m = self.live.0.get_mut();
        let mut dst = [0];
        let mut send =
            |loan: &[u64], dst: &mut [u64]| m.exchange(0, &roots, &removed, loan, dst).unwrap();
        let mut status = send(&[], &mut dst);
        while status == 1 {
            status = children(turn, dst[0], |loan| send(loan, &mut dst));
        }
        assert_eq!(status, 0);
    }
}

// The private unit test constructs the two Rust containers literally.
// Transfer that fixture to the same owner and project it back for indexing.
#[cfg(test)]
struct Mounts {
    retired: Vec<u32>,
    live: BTreeMap<SlotId, u32>,
}
#[cfg(test)]
impl Mounts {
    fn take(&mut self, id: SlotId) {
        let mut m = machine();
        for (&k, &v) in &self.live {
            assert!(m.restore(0, true, word(k), v).unwrap());
        }
        for &v in &self.retired {
            assert!(m.restore(0, false, 0, v).unwrap());
        }
        assert!(m.keep(0, word(id), false).unwrap());
        (self.live, self.retired) = Live(RefCell::new(m)).snapshot();
    }
}
