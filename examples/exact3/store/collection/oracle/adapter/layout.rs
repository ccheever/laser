use crate::storage::{catalog, RecordView};
use exact_collection_api::Refusal as R;
use exact_store_api::{Bound, Operation};
pub(crate) fn failure(e: Refusal) -> u32 {
    match e {
        Refusal::KeyOutOfBounds { .. } => 1,
        Refusal::ReservedKey => 2,
        Refusal::BatchOutOfBounds => 3,
        Refusal::Superseded { .. } => 4,
        Refusal::Busy => 5,
        Refusal::Full => 6,
        Refusal::HostFailure(_) => 7,
        #[cfg(not(target_arch = "wasm32"))]
        Refusal::AccessDenied(_) => 8,
        Refusal::NotAByteStore => 9,
        Refusal::UnsupportedFormat { .. } => 10,
        #[cfg(not(target_arch = "wasm32"))]
        Refusal::DifferentStoreKind { .. } => 11,
        #[cfg(not(target_arch = "wasm32"))]
        Refusal::DifferentPartition => 12,
        Refusal::CannotRecover(_) => 13,
    }
}
pub(crate) fn prepare<const ALLOW_LOCAL: bool>(
    schema: &Descriptor<'_>,
    store: &dyn StoreRead,
) -> Result<Option<(CollectionId, Batch)>, DescriptorError> {
    let words = catalog(schema.collections, schema.sources);
    let mut heap = vec![0; 128 + words.len() * 8];
    let mut phase = col_boundary::col_layout_begin(&words, ALLOW_LOCAL, &mut heap).unwrap();
    while phase != 0 {
        let h = &heap;
        let view = RecordView(h);
        let keys = h[11] as usize;
        let key = |i: usize| view.bytes(h[keys + 1 + i] as usize);
        let mut found = false;
        let result = match phase {
            1 => {
                let owned: Vec<_> = (0..h[keys] as usize).map(key).collect();
                store.read_many(&owned.iter().map(Vec::as_slice).collect::<Vec<_>>())
            }
            5 => store.read(&key(h[13] as usize)).map(|v| vec![v]),
            2..=4 => {
                let lo = view.bytes(h[14] as usize);
                let hi = view.bytes(h[15] as usize);
                store
                    .visit(
                        Range {
                            lo: Bound::Included(&lo),
                            hi: Bound::Excluded(&hi),
                            limit: 1,
                            reverse: false,
                        },
                        &mut |_, _| {
                            found = true;
                            false
                        },
                    )
                    .map(|()| vec![])
            }
            _ => unreachable!(),
        };
        let error = match result {
            Ok(values) => {
                for v in values {
                    let bytes = v.as_deref().unwrap_or_default();
                    heap.resize(heap.len() + 4 + bytes.len() / 4, 0);
                    if !col_boundary::col_layout_value(&mut heap, v.is_some(), bytes).unwrap() {
                        break;
                    }
                }
                0
            }
            Err(e) => failure(e),
        };
        phase = col_boundary::col_layout_step(&mut heap, error, found).unwrap();
    }
    let h = &heap;
    let id = u32::try_from(h[2]).expect("collection ABI range");
    match h[1] {
        0 => (),
        113 => return Err(DescriptorError::OwnershipChanged(id)),
        115 => return Err(DescriptorError::PagedOwnershipChanged(id)),
        114 => return Err(DescriptorError::OpenStore(id, reason(h[3]))),
        13 => return Err(DescriptorError::OpenStore(0, R::Full)),
        _ => unreachable!(),
    }
    let Ok(first) = u32::try_from(h[17]) else {
        return Ok(None);
    };
    let w = h[18] as usize;
    let view = RecordView(h);
    let writes = (1..=h[w] as usize).map(|i| {
        let op = h[w + i] as usize;
        let k = view.bytes(h[op] as usize);
        match h[op + 1] {
            0 => Operation::Delete(k),
            p => Operation::Put(k, view.bytes(p as usize)),
        }
    });
    Ok(Some((
        first,
        Batch::new(writes).expect("K checked the layout batch"),
    )))
}

pub(crate) fn reason(code: u64) -> R {
    match code {
        4 => R::WrongKey,
        13 => R::LostAuthority,
        14 => R::Full,
        15 => R::Busy,
        16 => R::IncompatibleStore,
        17 => R::DamagedStore,
        20 => R::HostFailure,
        21 => R::SchemaChanged,
        _ => unreachable!(),
    }
}
