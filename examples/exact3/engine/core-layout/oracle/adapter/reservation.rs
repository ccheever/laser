use super::*;

#[derive(Default)]
pub(crate) struct Reservations(Vec<u8>);

impl Reservations {
    pub(crate) fn entry(&self, id: &SlotId) -> Option<&str> {
        let r = cl_abi::cl_reservation_at(&self.0, id.slot, id.generation).unwrap();
        match r >> 32 {
            0 => None,
            1 => {
                let i = r as u32 as usize;
                let n = u32::from_le_bytes(self.0[i + 8..i + 12].try_into().unwrap()) as usize;
                Some(core::str::from_utf8(&self.0[i + 12..i + 12 + n]).unwrap())
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn get(&self, id: &SlotId) -> Option<Rc<str>> {
        self.entry(id).map(Rc::from)
    }
}

impl core::fmt::Debug for Reservations {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut result = f.debug_map();
        let mut bytes = self.0.as_slice();
        while !bytes.is_empty() {
            let mut fields = bytes[..12].chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap()));
            let id = SlotId {slot: fields.next().unwrap(), generation: fields.next().unwrap()};
            let n = fields.next().unwrap() as usize;
            result.entry(&id, &core::str::from_utf8(&bytes[12..12+n]).unwrap());
            bytes = &bytes[12+n..];
        }
        result.finish()
    }
}

impl crate::CoreLayoutDriver {
    pub(crate) fn clear_reservation(&mut self, id: SlotId) {
        self.change_reservation(id, 0, "").unwrap();
    }

    pub(crate) fn set_leaf_reservation(&mut self, id: SlotId, reservation: Option<&str>) -> Result<(),CoreFault> {
        self.change_reservation(id, 1 + u32::from(reservation.is_some()), reservation.unwrap_or(""))
    }

    fn change_reservation(&mut self, id: SlotId, op: u32, text: &str) -> Result<(),CoreFault> {
        let m = self.nodes.find(&crate::slot_key(id));
        let key = m.and_then(|m| m.key);
        let kind = m.map_or(0, |m| m.kind as u32);
        let flags = u32::from(cfg!(exact_select_control))
            | (u32::from(m.is_some_and(|m| m.style.content_sized_field())) << 1)
            | (u32::from(m.is_some_and(|m| m.is_caption)) << 2)
            | (u32::from(key.is_some()) << 3)
            | (u32::from(m.is_some_and(|m| self.is_tier2_text(m.kind, &m.style))) << 4)
            | (u32::from(self.txn_active) << 5)
            | (u32::from(self.reservations_before.is_some()) << 6)
            | (u32::from(m.is_some()) << 7);
        let write = |dst: &mut [u8]| cl_abi::cl_reservation_write(&self.reservations.0,
            id.slot, id.generation, kind, flags, op, text.as_bytes(), dst).unwrap();
        let receipt = write(&mut []);
        let action = (receipt >> 32) as u32;
        match action {
            0 => return Ok(()),
            4 => return Err(CoreFault::StaleSlot),
            5 => return Err(CoreFault::IntegerOverflow),
            _ => (),
        }
        let mut next = vec![0; receipt as u32 as usize];
        assert_eq!(write(&mut next), receipt);
        let old = core::mem::replace(&mut self.reservations, Reservations(next));
        if action & 16 != 0 {
            self.reservations_before = Some(old);
        }
        match action & 15 {
            1 => (),
            2 => self.mark_button_dirty(id),
            3 => self.refresh_leaf(id, key.unwrap()),
            _ => unreachable!(),
        }
        Ok(())
    }
}
