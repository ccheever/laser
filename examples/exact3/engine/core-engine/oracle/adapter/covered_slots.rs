use alloc::{vec, vec::Vec};
use ce_bindings as k;

pub(crate) struct CoveredHeaders {
    set: k::CeCoveredSlots,
    slots: Vec<u64>,
}

impl Default for CoveredHeaders {
    fn default() -> Self {
        Self {
            set: k::ce_input_headers_clear().unwrap(),
            slots: Vec::new(),
        }
    }
}

impl CoveredHeaders {
    pub(crate) fn clear(&mut self) {
        self.set = k::ce_input_headers_clear().unwrap();
    }

    pub(crate) fn walk(&self) -> bool {
        k::ce_input_headers_walk(self.set).unwrap()
    }

    pub(crate) fn live(&self) -> &[u64] {
        &self.slots[..self.set.count as usize]
    }

    pub(crate) fn leave(&mut self, path: &[exact_core::SlotId]) -> Vec<exact_core::SlotId> {
        let keys: Vec<_> = path
            .iter()
            .map(|s| u64::from(s.generation) << 32 | u64::from(s.slot))
            .collect();
        let mut found = vec![0; path.len()];
        let n =
            k::ce_input_headers_leave(&mut self.set, &mut self.slots, &keys, &mut found).unwrap();
        assert_ne!(n, u32::MAX);
        found[..n as usize]
            .iter()
            .map(|&i| path[i as usize])
            .collect()
    }

    pub(crate) fn publish(&mut self, resolved: &[u64]) -> Option<(Vec<u64>, Vec<u64>)> {
        let old = self.live();
        let mut ordered = vec![0; resolved.len()];
        let mut gone = vec![0; old.len()];
        let mut added = vec![0; resolved.len()];
        let mut counts = [0; 3];
        assert!(k::ce_publish_headers(
            old,
            resolved,
            &mut ordered,
            &mut gone,
            &mut added,
            &mut counts,
        )
        .unwrap());
        let next = &ordered[..counts[2] as usize];
        let mut left = vec![0; old.len()];
        let mut joined = vec![0; next.len()];
        #[cfg(test)]
        let previous = old.to_vec();
        if self.slots.len() < next.len() {
            self.slots.resize(next.len(), 0);
        }
        let status = k::ce_input_headers_replace(
            &mut self.set,
            &mut self.slots,
            next,
            &mut left,
            &mut joined,
        )
        .unwrap();
        assert_eq!(
            [self.set.leaving, self.set.entering, self.set.count],
            counts
        );
        left.truncate(self.set.leaving as usize);
        joined.truncate(self.set.entering as usize);
        #[cfg(test)]
        {
            assert!(left
                .iter()
                .copied()
                .eq(gone[..left.len()].iter().map(|&i| previous[i as usize])));
            assert!(joined
                .iter()
                .copied()
                .eq(added[..joined.len()].iter().map(|&i| next[i as usize])));
        }
        match status {
            1 => {
                assert!(left.is_empty() && joined.is_empty());
                None
            }
            2 => Some((left, joined)),
            _ => panic!("ordered covered headers refused"),
        }
    }
}

#[test]
fn shared_covered_headers_follow_publication_and_scroll() {
    let mut held = CoveredHeaders::default();
    let newer = 1u64 << 32;
    assert_eq!(
        held.publish(&[1, 0, newer, 1]),
        Some((vec![], vec![0, newer, 1]))
    );
    assert_eq!(held.publish(&[newer, 1, 0]), None);
    assert_eq!(held.publish(&[newer, 4]), Some((vec![0, 1], vec![4])));
    let mut sorted = vec![0; 3 + held.live().len()];
    assert!(k::ce_input_coverage(&[], held.live(), &mut sorted).unwrap());
    let path = [0, 4, newer];
    let mut found = [0; 3];
    let n = k::ce_input_covered_path(&sorted[3..], &path, &mut found).unwrap();
    assert_eq!(&found[..n as usize], &[1, 2]);
    let id = |slot, generation| exact_core::SlotId { slot, generation };
    assert!(held.walk());
    assert_eq!(held.leave(&[id(0, 0), id(4, 0)]), vec![id(4, 0)]);
    assert_eq!(held.live(), &[newer]);
    assert_eq!(held.publish(&[]), Some((vec![newer], vec![])));
    assert!(!held.walk());
    held.publish(&[0, newer, 4]).unwrap();
    let reverse = [id(4, 0), id(0, 1)];
    assert_eq!(held.leave(&reverse), reverse);
    assert_eq!(held.live(), &[0]);
    held.clear();
    assert!(!held.walk());
}
