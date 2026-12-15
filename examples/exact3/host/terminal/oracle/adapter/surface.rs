impl SurfaceSlot {
    fn transition(&mut self, op: u32, node: u32, a: u64, b: u64, guarded: bool) -> (u32, u64) {
        let mut words = [
            self.node_id.map_or(0, |n| u64::from(n) + 1),
            self.geometry.cols as u64,
            self.geometry.rows as u64,
            self.geometry.mount_gen,
            self.submitted_gen,
            self.presented_gen,
            self.last_flush_ms.into(),
            self.frame.is_some() as u64,
            0,
        ];
        let status =
            crate::k::term_surface_transition(&mut words, op, node, a, b, 2, guarded).unwrap();
        self.node_id = words[0].checked_sub(1).map(|n| u32::try_from(n).unwrap());
        self.geometry = SurfaceGeometry {
            cols: words[1] as usize,
            rows: words[2] as usize,
            visible: words[1] != 0 && words[2] != 0,
            mount_gen: words[3],
        };
        self.submitted_gen = words[4];
        self.presented_gen = words[5];
        self.last_flush_ms = u32::try_from(words[6]).unwrap();
        if words[7] == 0 {
            self.frame = None;
        }
        (status, words[8])
    }
    fn ack(&self, status: u32) -> PresentAck {
        PresentAck {
            submitted_gen: self.submitted_gen,
            presented_gen: self.presented_gen,
            dropped: matches!(status, 2 | 3),
            last_flush_ms: self.last_flush_ms,
        }
    }
}
