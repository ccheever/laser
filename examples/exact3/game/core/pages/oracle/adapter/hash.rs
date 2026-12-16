// Registered callbacks in the pinned game suites. Registration is by
// concrete producer, never by matching field layout. No other game
// implicitly opts into a callback because its bytes look similar.
use super::*;
use std::cell::Cell;

#[derive(Clone, Copy)]
pub(crate) struct PagedHash {
    pub initial: GcPageHash,
    pub fallback: fn(&dyn crate::AnyResource, bool) -> u64,
}
impl PagedHash {
    pub fn register<R: PagedResource>(fallback: fn(&dyn crate::AnyResource, bool) -> u64) -> Self {
        let kind = match std::any::type_name::<R>() {
            "suite::paged::Map" | "suite::paged_identity::Map" => 1,
            "suite::paged::Values" => 2,
            "exact_game_core::paged::registration_tests::Value" => 3,
            "suite::declarations::ResourceNested" => 4,
            _ => 0,
        };
        Self {
            initial: gc_pagehash_new(R::ID, kind).unwrap(),
            fallback,
        }
    }
    pub fn call(
        &self,
        slot: &Cell<GcPageHash>,
        value: Option<&dyn crate::AnyResource>,
        cached: bool,
    ) -> GcResourceHash {
        let mut state = slot.get();
        let GcPageHash { id, kind, .. } = self.initial;
        let mut words = vec![];
        let mut map = GcPagedMap::default();
        let mut values = vec![];
        let mut scalar = 0;
        let mut nested = vec![];
        let plan =
            gc_resource_hash_plan(false, false, cached, state.known, true, state.memo).unwrap();
        if let Some(resource) = value.filter(|_| plan.action == 3) {
            // The closed resources are private one-field records. Borrow
            // their canonical Data wire, never their native layout.
            let mut w = Writer::new();
            resource.encode(&mut w);
            let bytes = w.as_bytes();
            match kind {
                1 => {
                    let mut n = 8;
                    loop {
                        let cap = gc_pages_capacity(0, n).unwrap();
                        assert_ne!(cap, 0);
                        words = vec![0; cap as usize];
                        let m = gc_paged_map_decode(&mut words, bytes, 1, false).unwrap();
                        if m.status == 4 {
                            n = n.checked_mul(2).unwrap();
                            continue;
                        }
                        assert_eq!((m.status, m.at as usize), (0, bytes.len()));
                        map = GcPagedMap {
                            index: m.index,
                            rows: m.rows,
                        };
                        break;
                    }
                }
                2 => {
                    let mut chunks = bytes.chunks_exact(4);
                    let count = u32::from_le_bytes(chunks.next().unwrap().try_into().unwrap());
                    assert!(chunks.remainder().is_empty());
                    assert_eq!(count as usize, chunks.len());
                    values.extend(chunks.map(|b| u32::from_le_bytes(b.try_into().unwrap())));
                }
                3 => scalar = u32::from_le_bytes(bytes.try_into().unwrap()),
                4 => nested.extend_from_slice(bytes),
                _ => unreachable!(),
            }
        }
        let reply = gc_pagehash_call(
            &mut state,
            id,
            kind,
            cached,
            value.is_some(),
            &mut words,
            map,
            &values,
            scalar,
            &nested,
        )
        .unwrap();
        assert!(reply.valid);
        slot.set(state);
        reply
    }
}
