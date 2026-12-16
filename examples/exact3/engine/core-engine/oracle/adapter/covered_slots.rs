use alloc::{vec, vec::Vec};
use ce_bindings as k;

pub(crate) struct CoveredHeaders {
    set: k::CeCoveredSlots,
    slots: Vec<u64>,
}

impl Default for CoveredHeaders {
    fn default() -> Self {
        Self {
            set: k::ce_headers_clear().unwrap(),
            slots: Vec::new(),
        }
    }
}

impl CoveredHeaders {
    pub(crate) fn clear(&mut self) {
        self.set = k::ce_headers_clear().unwrap();
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.set.count == 0
    }

    pub(crate) fn live(&self) -> &[u64] {
        &self.slots[..self.set.count as usize]
    }

    pub(crate) fn remove(&mut self, key: u64) {
        assert!(k::ce_headers_edit(&mut self.set, &mut self.slots, key, false).unwrap());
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
        if counts[0] == 0 && counts[1] == 0 {
            return None;
        }
        let next = &ordered[..counts[2] as usize];
        let mut left = vec![0; old.len()];
        let mut joined = vec![0; next.len()];
        #[cfg(test)]
        let previous = old.to_vec();
        if self.slots.len() < next.len() {
            self.slots.resize(next.len(), 0);
        }
        assert!(k::ce_headers_replace(
            &mut self.set,
            &mut self.slots,
            next,
            &mut left,
            &mut joined,
        )
        .unwrap());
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
        Some((left, joined))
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
    held.remove(path[found[0] as usize]);
    assert_eq!(held.live(), &[newer]);
    assert_eq!(held.publish(&[]), Some((vec![newer], vec![])));
    assert!(held.is_empty());
    held.publish(&[0]).unwrap();
    held.clear();
    assert!(held.is_empty());
}
