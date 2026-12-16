// The index and free slots live in K. Only OS resources stay opaque.
#[derive(Default)]
struct Streams {
    table: k::SesLaunchIndex,
    rows: Vec<k::SesLaunchNode>,
    native: Vec<Option<UnixStream>>,
}

impl Streams {
    fn slot(&mut self, op: u32, id: usize) -> Option<usize> {
        let slot = k::ses_launch_index(&mut self.table, &mut self.rows, op, id as u64).unwrap();
        slot.checked_sub(1).map(|i| i as usize)
    }

    fn attach(&mut self, id: usize, stream: UnixStream) {
        let slot = self.slot(0, id).unwrap_or_else(|| {
            self.rows.push(Default::default());
            self.native.push(None);
            self.slot(0, id).unwrap()
        });
        self.native[slot] = Some(stream);
    }

    fn detach(&mut self, id: usize) {
        if let Some(slot) = self.slot(1, id) {
            self.native[slot] = None;
        }
    }

    fn shutdown(&mut self) {
        for rank in 0..self.table.count {
            let slot = self.slot(2, rank as usize).unwrap();
            let _ = self.native[slot]
                .as_ref()
                .unwrap()
                .shutdown(std::net::Shutdown::Read);
        }
    }
}
