use super::*;

// Leaves address stable holds. Branch nodes never own an Rc.
#[derive(Default, Clone)]
struct Page {
    tree: Vec<u32>,
    holds: Vec<Option<Rc<str>>>,
}

impl Page {
    fn find(&self, id: &SlotId) -> Option<&Rc<str>> {
        let i = cl_abi::cl_res_find(&self.tree, id.slot, id.generation).unwrap();
        self.holds.get(i as usize).and_then(Option::as_ref)
    }
    fn apply(&mut self, id: SlotId, text: Option<&str>) -> Result<(), CoreFault> {
        let index = loop {
            let n = cl_abi::cl_res_index(&mut self.tree, id.slot, id.generation, text.is_none())
                .map_err(|_| CoreFault::IntegerOverflow)?;
            if n == u32::MAX - 1 {
                // The K page has at most 2^28 distinct keys. Its largest
                // doubling fits the binding even with all branch records.
                let nodes = self.holds.len().max(4) * 2;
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

// K supplies a 36-bit loan address. Materialize only the occupied
// prefixes. A page is lent as one slice regardless of total map size.
type Pages = Vec<Vec<Vec<Vec<Option<Box<Page>>>>>>;
#[derive(Default, Clone)]
pub(crate) struct Reservations(Pages);

fn address(id: &SlotId) -> [usize; 4] {
    let page = cl_abi::cl_res_page(id.slot, id.generation).unwrap();
    [27, 18, 9, 0].map(|shift| ((page >> shift) & 511) as usize)
}
fn lend<T: Default>(pool: &mut Vec<T>, i: usize) -> Result<&mut T, CoreFault> {
    if pool.len() <= i {
        pool.try_reserve_exact(i + 1 - pool.len())?;
        pool.resize_with(i + 1, T::default);
    }
    Ok(&mut pool[i])
}

impl Reservations {
    fn find(&self, id: &SlotId) -> Option<&Rc<str>> {
        let [a, b, c, d] = address(id);
        self.0.get(a)?.get(b)?.get(c)?.get(d)?.as_ref()?.find(id)
    }
    pub(crate) fn entry(&self, id: &SlotId) -> Option<&str> {
        self.find(id).map(AsRef::as_ref)
    }
    pub(crate) fn get(&self, id: &SlotId) -> Option<Rc<str>> {
        self.find(id).cloned()
    }

    fn apply(&mut self, id: SlotId, text: Option<&str>) -> Result<(), CoreFault> {
        let [a, b, c, d] = address(&id);
        let page = lend(lend(lend(lend(&mut self.0, a)?, b)?, c)?, d)?;
        page.get_or_insert_with(Default::default).apply(id, text)
    }
}

// Only state.rs debug formatting needs a merged order across pages.
impl core::fmt::Debug for Reservations {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut entries = Vec::new();
        for page in self.0.iter().flatten().flatten().flatten().flatten() {
            for (i, hold) in page.holds.iter().enumerate() {
                if let Some(s) = hold {
                    entries.push((
                        SlotId {
                            slot: page.tree[3 * i + 1],
                            generation: page.tree[3 * i + 2],
                        },
                        s,
                    ));
                }
            }
        }
        entries.sort_unstable_by_key(|item| item.0);
        f.debug_map().entries(entries).finish()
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
        let previous = old.unwrap_or("").as_bytes();
        let bytes = text.as_bytes();
        let total = previous.len().max(bytes.len());
        let action = if total <= 4096 {
            cl_abi::cl_res_change(kind, flags, op, old.is_some(), previous, bytes)
                .map_err(|_| CoreFault::IntegerOverflow)?
        } else {
            let mut at: usize = 0;
            loop {
                let part = |s: &[u8]| at.min(s.len())..(at + 4096).min(s.len());
                let next = cl_abi::cl_res_chunk(
                    kind,
                    flags,
                    op,
                    old.is_some(),
                    at + 4096 >= total,
                    &previous[part(previous)],
                    &bytes[part(bytes)],
                )
                .map_err(|_| CoreFault::IntegerOverflow)?;
                if next != 6 {
                    break next;
                }
                at += 4096;
            }
        };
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
