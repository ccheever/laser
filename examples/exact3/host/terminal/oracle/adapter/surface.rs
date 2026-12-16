type Slots = Vec<(String, SurfaceSlot)>;

fn slot_index(slots: &Slots, id: &str) -> Option<usize> {
    let idx = crate::term_indices(
        slots.iter().map(|(name, _)| name.as_str()),
        std::iter::once(id),
    );
    idx[0].checked_sub(1).map(|i| i as usize)
}

fn slot_entry<'a>(slots: &'a mut Slots, id: &str) -> (&'a mut SurfaceSlot, bool) {
    let i = slot_index(slots, id);
    let pos = i.unwrap_or_else(|| {
        slots.push((id.to_owned(), SurfaceSlot::default()));
        slots.len() - 1
    });
    (&mut slots[pos].1, i.is_some())
}

impl SurfaceSlot {
    fn transition(&mut self, op: u32, node: u32, a: u64, b: u64, guarded: bool) -> (u32, u64) {
        self.state[8] = 0;
        let status =
            crate::k::term_surface_transition(&mut self.state, op, node, a, b, 2, guarded).unwrap();
        if self.state[7] == 0 {
            self.frame = None;
        }
        (status, self.state[8])
    }
    fn geometry(&self) -> SurfaceGeometry {
        SurfaceGeometry {
            cols: self.state[1] as usize,
            rows: self.state[2] as usize,
            visible: self.state[1] != 0 && self.state[2] != 0,
            mount_gen: self.state[3],
        }
    }
    fn ack(&self, status: u32) -> PresentAck {
        PresentAck {
            submitted_gen: self.state[4],
            presented_gen: self.state[5],
            dropped: matches!(status, 2 | 3),
            last_flush_ms: self.state[6].try_into().unwrap(),
        }
    }
}
