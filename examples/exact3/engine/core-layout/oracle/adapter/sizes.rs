pub(crate) struct NaturalSizes(RefCell<cl_abi::sizes::host::Session>);

impl NaturalSizes {
    pub(crate) fn new() -> Self {
        let mut session = cl_abi::sizes::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(RefCell::new(session))
    }
    fn call(
        &self,
        op: u32,
        txn: bool,
        id: SlotId,
        node: u32,
        kind: u32,
        size: Option<(f32, f32)>,
    ) -> u64 {
        let (w, h) = size.unwrap_or_default();
        cl_abi::cl_sizes(
            &mut self.0.borrow_mut(),
            op,
            txn,
            id.slot,
            id.generation,
            node,
            kind,
            size.is_some(),
            w.to_bits(),
            h.to_bits(),
        )
        .unwrap()
    }
    pub(crate) fn get(&self, id: SlotId) -> Option<(f32, f32)> {
        let pair = self.call(0, false, id, 0, 0, None);
        (pair != 0).then(|| {
            (
                f32::from_bits((pair >> 32) as u32),
                f32::from_bits(pair as u32),
            )
        })
    }
    pub(crate) fn control(&self, op: u32, index: u32) -> u64 {
        self.call(op, false, SlotId::initial(index), 0, 0, None)
    }
}

impl super::CoreLayoutDriver {
    pub(crate) fn clear_intrinsic(&mut self, id: SlotId) {
        assert!(matches!(
            self.intrinsic.call(2, self.txn_active, id, 0, 0, None),
            0 | 6
        ));
    }
    pub(crate) fn set_image_intrinsic(
        &mut self,
        id: SlotId,
        size: Option<(f32, f32)>,
    ) -> Result<(), CoreFault> {
        let meta = self.nodes.find(&super::slot_key(id));
        let key = meta.and_then(|m| m.key);
        let node = match meta {
            None => 0,
            Some(m) if m.is_caption => 2,
            Some(_) if key.is_some() => 1,
            _ => 3,
        };
        let kind = meta.map_or(0, |m| m.kind as u32);
        match self
            .intrinsic
            .call(1, self.txn_active, id, node, kind, size)
        {
            0 | 6 => (),
            1 => return Err(CoreFault::TypeMismatch),
            2 => return Err(CoreFault::MalformedStyle),
            3 => return Err(CoreFault::StaleSlot),
            4 => self.refresh_leaf(id, key.unwrap()),
            5 => self.mark_button_dirty(id),
            _ => panic!("natural size storage refused"),
        }
        Ok(())
    }
}
