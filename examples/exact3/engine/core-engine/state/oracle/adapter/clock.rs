// Registry slots are borrows of the corresponding Rust payloads.
impl ClockArm {
    fn fields(&self, captured: bool) -> [u64; 6] {
        [
            self.serial,
            self.active as u64,
            self.mode as u64,
            self.selected as u64,
            captured as u64,
            0,
        ]
    }

    fn transition(&mut self, op: u32, clock: bool, shown: bool, captured: bool) -> [u64; 6] {
        let mut r = self.fields(captured);
        assert_eq!(
            state_k::ce_state_arm_change(&mut r, op, clock, shown).unwrap(),
            0,
            "clock arm identities exhausted"
        );
        self.serial = r[0];
        self.active = r[1] != 0;
        self.mode = [
            ClockMode::Default,
            ClockMode::Plain,
            ClockMode::Captured,
            ClockMode::Disabled,
        ][r[2] as usize];
        self.selected = r[3] != 0;
        r
    }
}

fn state_queue(len: usize) -> [u64; 211] {
    let mut q = [0; 211];
    q[0] = len as u64;
    q
}

impl<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32>
    CoreEngine<DATA, EDITS, ROUTES, SELECT>
where
    Self: DataPath,
{
    fn bind_source(&mut self, source: Option<Box<dyn FnMut() -> f64>>) {
        let mut slots = [0; 4];
        assert_eq!(
            state_k::ce_state_bind_clock(
                source.is_none(),
                self.session.is_some(),
                self.timing.clock.is_some(),
                self.timing.arm.before_open.is_some(),
                self.timing.arm.active,
                &mut slots
            )
            .unwrap(),
            0
        );
        let mut registry = [
            None,
            self.timing.clock.take(),
            self.timing.arm.before_open.take(),
            source,
        ];
        self.timing.clock = registry[slots[0] as usize].take();
        self.timing.arm.before_open = registry[slots[1] as usize].take();
        drop(registry[slots[2] as usize].take());
        self.timing.arm.active = slots[3] != 0;
    }

    fn state_sample(&mut self, purpose: u32, stamped: bool, order: u32) -> Option<f64> {
        let epoch = self.view.scene.session();
        let row = &mut self.timing.arm.request;
        match state_k::ce_state_read_begin(
            row,
            epoch,
            self.timing.clock.is_some() as u32,
            purpose,
            stamped,
            order,
        )
        .unwrap()
        {
            0 => None,
            3 => {
                let serial = row[1];
                let source = row[3] as u32;
                assert_eq!(source, 1);
                let sample = self.timing.clock.as_mut().unwrap()();
                let mut result = 0;
                let floor = self.session.as_ref().map_or(0., Session::now);
                assert_eq!(
                    state_k::ce_state_read_complete(
                        row,
                        serial,
                        epoch,
                        source,
                        0,
                        1,
                        sample.to_bits(),
                        floor,
                        &mut result
                    )
                    .unwrap(),
                    0
                );
                Some(f64::from_bits(result))
            }
            _ => panic!("invalid clock request"),
        }
    }
}
