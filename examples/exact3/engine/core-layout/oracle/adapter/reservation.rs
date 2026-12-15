use super::*;

// Leaves address stable holds. Branch nodes never own an Rc.
#[derive(Default, Clone)]
pub(crate) struct Reservations {
    tree: Vec<u32>,
    holds: Vec<Option<Rc<str>>>,
}

impl Reservations {
    fn find(&self, id: &SlotId) -> Option<&Rc<str>> {
        let i = cl_abi::cl_res_find(&self.tree, id.slot, id.generation).unwrap();
        self.holds.get(i as usize).and_then(Option::as_ref)
    }
    pub(crate) fn entry(&self, id: &SlotId) -> Option<&str> {
        self.find(id).map(AsRef::as_ref)
    }
    pub(crate) fn get(&self, id: &SlotId) -> Option<Rc<str>> {
        self.find(id).cloned()
    }

    fn apply(&mut self, id: SlotId, text: Option<&str>) -> Result<(), CoreFault> {
        let index = loop {
            let n = cl_abi::cl_res_index(&mut self.tree, id.slot, id.generation, text.is_none())
                .map_err(|_| CoreFault::IntegerOverflow)?;
            if n == u32::MAX - 1 {
                let nodes = self
                    .holds
                    .len()
                    .max(4)
                    .checked_mul(2)
                    .ok_or(CoreFault::IntegerOverflow)?;
                if nodes > u32::MAX as usize / 3 {
                    return Err(CoreFault::IntegerOverflow);
                }
                self.tree.try_reserve_exact(3 * nodes - self.tree.len())?;
                self.holds.try_reserve_exact(nodes - self.holds.len())?;
                self.tree.resize(3 * nodes, 0);
                self.holds.resize(nodes, None);
            } else if n == u32::MAX || n == 0 {
                return Err(CoreFault::IntegerOverflow);
            } else {
                break n as usize;
            }
        };
        self.holds[index] = text.map(Rc::from);
        Ok(())
    }
}

// Diagnostic projection only, in the tree's in-order sequence (state.rs).
impl core::fmt::Debug for Reservations {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut result = f.debug_map();
        let mut stack = Vec::new();
        if let Some(&root) = self.tree.first() {
            if root != 0 {
                stack.push(root);
            }
        }
        while let Some(i) = stack.pop() {
            let p = i as usize * 3;
            if let Some(s) = &self.holds[i as usize] {
                result.entry(
                    &SlotId {
                        slot: self.tree[p + 1],
                        generation: self.tree[p + 2],
                    },
                    s,
                );
            } else {
                stack.push(self.tree[p + 2]);
                stack.push(self.tree[p + 1]);
            }
        }
        result.finish()
    }
}
impl crate::CoreLayoutDriver {
    pub(crate) fn clear_reservation(&mut self, id: SlotId) {
        self.change_reservation(id, 0, "").unwrap();
    }

    pub(crate) fn set_leaf_reservation(
        &mut self,
        id: SlotId,
        reservation: Option<&str>,
    ) -> Result<(), CoreFault> {
        self.change_reservation(
            id,
            1 + u32::from(reservation.is_some()),
            reservation.unwrap_or(""),
        )
    }

    fn change_reservation(&mut self, id: SlotId, op: u32, text: &str) -> Result<(), CoreFault> {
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
        let old = self.reservations.entry(&id);
        let action = cl_abi::cl_res_change(
            kind,
            flags,
            op,
            old.is_some(),
            old.unwrap_or("").as_bytes(),
            text.as_bytes(),
        )
        .map_err(|_| CoreFault::IntegerOverflow)?;
        match action {
            0 => return Ok(()),
            4 => return Err(CoreFault::StaleSlot),
            5 => return Err(CoreFault::IntegerOverflow),
            _ => (),
        }
        let snapshot = (action & 16 != 0).then(|| self.reservations.clone());
        self.reservations.apply(id, (op == 2).then_some(text))?;
        if let Some(prior) = snapshot {
            self.reservations_before = Some(prior);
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
