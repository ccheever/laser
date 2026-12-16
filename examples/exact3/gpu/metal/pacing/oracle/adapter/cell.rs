// Only an opaque SDK retain is held outside the generated row.
#[derive(Default)]
pub(super) struct PendingLoan {
    row: gm_pacing_store::GmPacingCell,
    pub(super) drawable: Option<ffi::SendDrawable>,
}
impl PendingLoan {
    pub(super) fn is_some(&self) -> bool { self.row.pending.run != 0 }
    pub(super) fn is_none(&self) -> bool { !self.is_some() }
    pub(super) fn take(&mut self) -> Option<Pending> {
        self.exchange(None, 0, 0)
    }
    // An occupied display-link tick can have no drawable. Read the K
    // occupancy bit before lending the optional retain under the slot lock.
    pub(super) fn with_update<T>(&self, read: impl FnOnce(Option<&ffi::SendDrawable>) -> T) -> Option<T> {
        self.is_some().then(|| read(self.drawable.as_ref()))
    }
    pub(super) fn replace(&mut self, pending: Pending) -> Option<Pending> {
        self.exchange(Some(pending), 1, 0)
    }
    pub(super) fn for_frame(pending: Pending) -> (Self, DisplayUpdate) {
        let mut cell = Self::default();
        let displaced = cell.replace(pending);
        assert!(displaced.is_none() && cell.is_some());
        let update = Self::display(cell.row.update);
        (cell, update)
    }
    fn display(update: gm_pacing_store::GmUpdate) -> DisplayUpdate {
        DisplayUpdate {
            serial: update.serial,
            arrived: f64::from_bits(update.arrived_bits),
            target: f64::from_bits(update.target_bits),
            target_presentation: f64::from_bits(update.presentation_bits),
            drawable_id: update.drawable_id as usize,
        }
    }
    fn publish(&mut self, pending: Pending, serial: u64) -> Option<Pending> {
        self.exchange(Some(pending), 2, serial)
    }
    fn exchange(&mut self, input: Option<Pending>, op: u32, serial: u64) -> Option<Pending> {
        let mut update = input.as_ref().map_or_else(Default::default, |p| {
            gm_pacing_store::GmUpdate {
                serial: p.update.serial,
                arrived_bits: p.update.arrived.to_bits(),
                target_bits: p.update.target.to_bits(),
                presentation_bits: p.update.target_presentation.to_bits(),
                drawable_id: p.update.drawable_id as u64,
            }
        });
        let incoming = input.and_then(|p| p.drawable);
        let old = gm_pacing_store::gm_pacing_exchange(
            &mut self.row, &mut update, op, serial, incoming.is_some(),
        ).unwrap();
        let drawable = std::mem::replace(&mut self.drawable, incoming);
        assert_eq!(old == 2, drawable.is_some());
        (old != 0).then(|| Pending {
            drawable,
            update: Self::display(update),
        })
    }
}
