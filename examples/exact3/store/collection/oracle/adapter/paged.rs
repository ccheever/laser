use crate::layout::{failure, reason};
use crate::storage::catalog;
use col_boundary as k;
fn descriptor_error(h: &[u64]) -> DescriptorError {
    use DescriptorError::*;
    let (a, b, c) = (u32::try_from(h[2]).expect("collection ABI range"), u32::try_from(h[3]).expect("collection ABI range"), u32::try_from(h[4]).expect("collection ABI range"));
    match h[1] {
        101 => DuplicateSource(a),
        102 => DuplicateCollection(a),
        103 => DuplicateField(a, b),
        104 => MissingField(a, b),
        105 => NullableProjection(a, b),
        106 => ApartField(a, b),
        107 => ApartCount(a),
        108 => EmptyPrimary(a),
        109 => InvalidPrefix(a),
        110 => UnknownCollection(a, b),
        111 => DuplicateOwner(a, b, c),
        112 => MissingOwner(a),
        114 => OpenStore(a, page_reason(b)),
        116 => PagedSourceOwnershipChanged(a),
        117 => OpenSource(a, page_reason(b)),
        _ => unreachable!("descriptor {}", h[1]),
    }
}
fn page_reason(n: u32) -> Refusal {
    match n {
        7 => Refusal::WrongSource,
        9 => Refusal::WrongShape,
        _ => reason(n as u64),
    }
}
#[inline(never)]
pub(crate) fn check_flat_sources(
    schema: &Descriptor<'_>,
    store: &dyn StoreRead,
) -> Result<(), DescriptorError> {
    let spec = catalog(schema.collections, schema.sources);
    let mut h = vec![0; 128 + 8 * spec.len()];
    let mut key = [0; 10];
    let mut n = k::col_flat_begin(&spec, &mut h, &mut key).unwrap();
    while n > 0 {
        let (v, e) = match store.read(&key[..n as usize]) {
            Ok(v) => (v, 0),
            Err(e) => (None, failure(e)),
        };
        n = k::col_flat_step(
            &mut h,
            v.is_some(),
            v.as_deref().unwrap_or_default(),
            e,
            &mut key,
        )
        .unwrap();
    }
    if h[1] == 0 {
        Ok(())
    } else {
        Err(descriptor_error(&h))
    }
}
fn apart_fields(c: &Collection<'_>) -> std::vec::IntoIter<u8> {
    let spec = catalog(std::slice::from_ref(c), &[]);
    let mut h = vec![0; 128 + 8 * spec.len()];
    let mut bytes = vec![0; 4 * c.fields.len()];
    let n = k::col_page_fields(&spec, &mut h, &mut bytes).unwrap();
    assert_ne!(n, u32::MAX);
    bytes.truncate(n as usize);
    bytes.into_iter()
}
impl<'a> PagedCollection<'a> {
    pub fn admit(
        schema: &'a Descriptor<'a>,
        source: SourceId,
        app_id: &'a str,
        name: &'a str,
    ) -> Result<Self, DescriptorError> {
        let spec = catalog(schema.collections, schema.sources);
        let mut h = vec![0; 128 + 8 * spec.len()];
        if k::col_page_admit(&spec, source, app_id.as_bytes(), name.as_bytes(), &mut h).unwrap()
            == 0
        {
            return Err(descriptor_error(&h));
        }
        let collection = &schema.collections[h[5] as usize];
        Ok(Self {
            schema,
            collection,
            source,
            names: (app_id, name),
            rank: u32::try_from(h[6]).ok().map(|v| v as usize),
            declaration: checkpoint::declaration(collection),
        })
    }
    pub fn prepare_open(self, store: &dyn StoreRead) -> Result<PreparedPages<'a>, DescriptorError> {
        let (code, _, _) = self.recover_page(store, true);
        match code {
            50..=52 => Ok(PreparedPages(self, code == 52)),
            115 => Err(DescriptorError::PagedOwnershipChanged(self.collection.id)),
            _ => Err(DescriptorError::OpenStore(
                self.collection.id,
                page_reason(code),
            )),
        }
    }
    fn recover_page(
        &self,
        store: &(impl StoreRead + ?Sized),
        opening: bool,
    ) -> (u32, [u64; 9], [u8; 32]) {
        let mut keys = [0; 49];
        assert!(k::col_page_keys(self.collection.id, self.source, &mut keys).unwrap());
        let (values, error) = match store.read_many(&[&keys[..10], &keys[10..21], &keys[21..28]]) {
            Ok(v) => (v, 0),
            Err(e) => (vec![], failure(e)),
        };
        let v = |i: usize| values.get(i).and_then(|v| v.as_deref());
        let fields: Vec<_> = apart_fields(self.collection).collect();
        let mut state = [0; 9];
        let mut rows = [0; 32];
        let Ok(count)=u32::try_from(values.len()) else {return (17,state,rows)};
        let mut code = k::col_page_resume(
            opening,
            self.source,
            error,
            count,
            v(0).is_some(),
            v(1).is_some(),
            v(0).unwrap_or_default(),
            v(2).unwrap_or_default(),
            &fields,
            self.names.0.as_bytes(),
            self.names.1.as_bytes(),
            &self.declaration,
            &mut state,
            &mut rows,
        )
        .unwrap();
        while matches!(code, 53 | 54) {
            let mut found = false;
            let r = match code {
                53 => store.read(&keys[28..35]).map(|v| found = v.is_some()),
                54 => store.visit(
                    Range {
                        lo: Bound::Included(&keys[35..42]),
                        hi: Bound::Excluded(&keys[42..]),
                        limit: 1,
                        reverse: false,
                    },
                    &mut |_, _| {
                        found = true;
                        false
                    },
                ),
                _ => unreachable!(),
            };
            code = k::col_page_probe(code, r.err().map_or(0, failure), found, &state).unwrap();
        }
        (code, state, rows)
    }
    fn resume(
        &self,
        store: &(impl StoreRead + ?Sized),
    ) -> Result<(u64, Option<Checkpoint>), Refusal> {
        let (code, state, rows) = self.recover_page(store, false);
        match code {
            50 => Ok((state[8], None)),
            51 => Ok((
                state[8],
                Some(Checkpoint::unpack(state[..8].try_into().unwrap(), rows)),
            )),
            _ => Err(page_reason(code)),
        }
    }
}
