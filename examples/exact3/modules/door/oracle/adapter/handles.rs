use crate::store::Store;

#[derive(Clone, Debug, Default)]
pub struct HandleTable {
    k: Store,
    records: crate::store::Borrowed<SharedHandleRecord>,
    released: std::cell::OnceCell<Vec<HandleId>>,
}
impl HandleTable {
    pub fn allocate(
        &mut self,
        kind: impl Into<String>,
        package_id: impl Into<String>,
        provider: impl Into<String>,
        binding: Binding,
        session_id: u64,
        generation: u64,
    ) -> HandleId {
        self.k.call(16, &[]);
        let (kind, package_id, provider) = (kind.into(), package_id.into(), provider.into());
        let k = &self.k;
        let id = HandleId(k.call(
            17,
            &[
                0,
                k.name(&kind),
                k.name(&package_id),
                k.name(&provider),
                binding as u64,
                session_id,
                generation,
            ],
        ));
        self.records.reset();
        id
    }
    pub fn retain(&mut self, id: HandleId, s: u64, g: u64) -> Result<u32, DoorError> {
        let reason = match self
            .k
            .call(11, &[id.0, s, g, u64::from(!cfg!(debug_assertions))])
        {
            0 => crate::reason(28, id.0, 0, "", "", ""),
            1 => crate::reason(29, id.0, 0, "", "", ""),
            n => {
                let count = match n {
                    4294967296 => panic!("attempt to add with overflow"),
                    4294967297 => 0,
                    4294967298 => 1,
                    _ => u32::try_from(n).unwrap(),
                };
                self.records.reset();
                return Ok(count);
            }
        };
        Err(DoorError::HandleMismatch { reason })
    }
    pub fn validate_for_consumer(
        &self,
        id: HandleId,
        expected_kind: &str,
        s: u64,
        g: u64,
        b: Binding,
        bridge: bool,
    ) -> Result<&SharedHandleRecord, DoorError> {
        let reason = match self.k.call(
            12,
            &[
                id.0,
                s,
                g,
                self.k.name(expected_kind),
                b as u64,
                bridge as u64,
            ],
        ) {
            0 => crate::reason(30, id.0, 0, "", "", ""),
            1 => crate::reason(32, id.0, s, &crate::reason(37, g, 0, "", "", ""), "", ""),
            2 => crate::reason(
                33,
                id.0,
                0,
                &crate::store::debug_string(&self.k.text(self.k.answer(1))),
                &crate::store::debug_string(expected_kind),
                "",
            ),
            3 => crate::reason(31, id.0, self.k.answer(4), "", "", ""),
            4 => {
                let k = &self.k;
                return Ok(self
                    .records
                    .get(k, 10, id.0, |row| SharedHandleRecord {
                        id: HandleId(k.get(row, 0)),
                        kind: k.text(k.get(row, 1)),
                        package_id: k.text(k.get(row, 2)),
                        provider: k.text(k.get(row, 3)),
                        binding: crate::binding(k.get(row, 4)),
                        session_id: k.get(row, 5),
                        generation: k.get(row, 6),
                        ref_count: u32::try_from(k.get(row, 7)).unwrap(),
                    })
                    .unwrap());
            }
            _ => unreachable!(),
        };
        Err(DoorError::HandleMismatch { reason })
    }
    fn releases(&self, start: usize) -> Vec<HandleId> {
        let mut ids = vec![0; self.k.count(11) - start];
        self.k.releases(start as u64, &mut ids);
        ids.into_iter().map(HandleId).collect()
    }
    pub fn release(&mut self, id: HandleId) -> bool {
        self.records.reset();
        self.released.take();
        self.k.call(13, &[id.0]) != 0
    }
    pub fn destroy_session(&mut self, s: u64) -> Vec<HandleId> {
        self.records.reset();
        self.released.take();
        let start = usize::try_from(self.k.call(14, &[s])).unwrap();
        self.releases(start)
    }
    pub fn active_count(&self) -> usize {
        self.k.count(10)
    }
    pub fn released_order(&self) -> &[HandleId] {
        self.released.get_or_init(|| self.releases(0))
    }
}
