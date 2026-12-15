use crate::layout::failure;
use crate::storage::RecordView;
use std::cell::RefCell;
pub(crate) struct Origin<'a> {
    pub(crate) collection: &'a Collection<'a>,
    pub(crate) links: OriginLinks,
    head_key: Vec<u8>,
    keys: [u8; 21],
    catalog: Vec<u8>,
    pub(crate) h: RefCell<Vec<u64>>,
}

fn why(code: u32, h: &[u64], name: &str) -> OriginRefusal {
    use OriginRefusal::*;
    let field = |i: usize| {
        String::from_utf8(RecordView(h).bytes(h[i] as usize))
            .unwrap()
            .into_boxed_str()
    };
    match code {
        301 => SourceAssigned,
        302 => IdCollision,
        303 => InvalidCatalog,
        304 => Descriptor,
        305 => ProductLinks { name: name.into() },
        306 => OtherApp {
            app: field(11),
            name: field(12),
        },
        307 => NotOpen,
        308 => Damaged,
        309 => RecoveryRequired,
        401 => Store(StoreWhy::CorrectKeySize),
        402 => Store(StoreWhy::UseApplicationKey),
        403 => Store(StoreWhy::ReduceBatch),
        404 => Store(StoreWhy::OpenAsCurrentWriter),
        405 => Store(StoreWhy::RetryWhenAvailable),
        406 => Store(StoreWhy::FreeSpaceAndRetry),
        407 => Store(StoreWhy::ReopenStore),
        408 => Store(StoreWhy::UseByteStoreDirectory),
        409 => Store(StoreWhy::UseCompatibleBuild),
        410 => Store(StoreWhy::RestoreIntactStore),
        _ => unreachable!("origin code {code}"),
    }
}
fn received(v: [u64; 3]) -> OriginHead {
    OriginHead {
        seq: v[0],
        last_op: (v[0] != 0).then_some(exact_collection_api::origin::OperationId {
            epoch: v[1],
            counter: v[2],
        }),
    }
}

impl Origin<'_> {
    pub(crate) fn checked<T>(&self, result: Result<T, OriginRefusal>) -> Result<T, OriginRefusal> {
        assert!(col_boundary::col_origin_checked(
            &mut self.h.borrow_mut(),
            matches!(result, Err(OriginRefusal::Damaged))
        )
        .unwrap());
        result
    }
    fn gate(
        &self,
        uncertain: bool,
        opening: bool,
        app: &str,
        name: &str,
    ) -> Result<(), OriginRefusal> {
        let h = self.h.borrow();
        match col_boundary::col_origin_gate(&h, uncertain, opening, app.as_bytes(), name.as_bytes())
            .unwrap()
        {
            1 | 2 => Ok(()),
            n => Err(why(n, &h, name)),
        }
    }
    fn recover(&self, store: &impl Store) -> Result<Option<OriginHead>, OriginRefusal> {
        let keys = [&self.keys[14..17], &self.keys[..7], &self.keys[7..14]];
        let (values, error) = match store.get_many(&keys) {
            Ok(v) => (v, 0),
            Err(e) => (vec![], failure(e)),
        };
        let get = |i: usize| values.get(i).and_then(|v| v.as_deref());
        let mut h = self.h.borrow_mut();
        let mut result = [0; 3];
        let catalog = get(0);
        let head = get(1);
        let size = h[10] as usize + 4 + catalog.map_or(0, |s| s.len() / 8);
        if size > h.len() {
            h.resize(size, 0)
        }
        let mut code = col_boundary::col_recover(
            &mut h,
            &self.catalog,
            catalog.unwrap_or_default(),
            head.unwrap_or_default(),
            catalog.is_some(),
            head.is_some(),
            u32::try_from(get(2).map_or(0, |s| s.len())).map_err(|_| OriginRefusal::Damaged)?,
            u32::try_from(values.len()).map_err(|_| OriginRefusal::Damaged)?,
            error,
            &mut result,
        )
        .unwrap();
        if code == 3 {
            let mut occupied = false;
            let status = store.range(
                Range {
                    lo: Bound::Included(&self.keys[17..19]),
                    hi: Bound::Excluded(&self.keys[19..21]),
                    reverse: false,
                    limit: 1,
                },
                &mut |_, _| {
                    occupied = true;
                    false
                },
            );
            code = col_boundary::col_occupancy(&mut h, occupied, status.err().map_or(0, failure))
                .unwrap();
        }
        match code {
            4 => Ok(None),
            5 => Ok(Some(received(result))),
            n => Err(why(n, &h, "")),
        }
    }
}
pub(crate) fn store_reason(error: StoreRefusal) -> OriginRefusal {
    why(
        col_boundary::col_origin_reason(failure(error)).unwrap(),
        &[],
        "",
    )
}

impl<S: Store> Engine<'_, S> {
    fn origin_tx(
        &mut self,
        kind: u32,
        mut write: Option<(Vec<Write>, OriginHead)>,
    ) -> Result<bool, OriginRefusal> {
        let mut done = 0;
        let mut failure_code = 0;
        let mut ops = Vec::new();
        let mut batch = None;
        loop {
            let origin = self.selected_origin()?;
            done = col_boundary::col_origin_tx(kind, done, failure_code).unwrap();
            match done {
                10 => ops.push(Operation::Put(
                    origin.keys[14..17].to_vec(),
                    origin.catalog.clone(),
                )),
                11 => ops.push(Operation::Put(
                    origin.head_key.clone(),
                    records::encode_head(OriginHead::default()),
                )),
                12 => match Batch::new(std::mem::take(&mut ops)) {
                    Ok(b) => batch = Some(b),
                    Err(e) => failure_code = failure(e),
                },
                13 => {
                    let (writes, head) = write.take().unwrap();
                    batch =
                        Some(origin.checked(records::stage(origin, &self.store, writes, head))?);
                }
                14 => batch = Some(Batch::default()),
                15 => {
                    let code = self
                        .commit_store(batch.as_ref().unwrap(), Durability::Strict)
                        .err()
                        .map_or(0, failure);
                    let origin = self.selected_origin()?;
                    let result = col_boundary::col_origin_finish(
                        &mut origin.h.borrow_mut(),
                        kind != 2,
                        code,
                    )
                    .unwrap();
                    return match result {
                        5 => Ok(true),
                        6 => Ok(false),
                        n => Err(why(n, &[], "")),
                    };
                }
                n => return Err(why(n, &[], "")),
            }
        }
    }
}
