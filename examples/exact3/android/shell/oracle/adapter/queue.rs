#[derive(Clone)]
struct InputQueue {
    state: [u32; 2],
    pins: [Option<Arc<InputRecord>>; 64],
}
impl Default for InputQueue {
    fn default() -> Self {
        Self {
            state: [0; 2],
            pins: std::array::from_fn(|_| None),
        }
    }
}
struct InputRecord {
    input: Input,
    moves_before: Option<Arc<Moves>>,
}
impl InputQueue {
    fn push(&mut self, input: Input, moves_before: Option<Arc<Moves>>) {
        let count = moves_before.as_ref().map_or(0, |m| m.len);
        let slot = ash::ash_settle(&mut self.state, u32::try_from(count).unwrap()).unwrap();
        assert_ne!(slot, 64);
        self.pins[slot as usize] = Some(Arc::new(InputRecord {
            input,
            moves_before,
        }));
    }
    fn records(&self) -> impl Iterator<Item = &InputRecord> + '_ {
        (0..self.state[0]).map(|i| {
            let index = ash::ash_record(&self.state, i).unwrap() as usize;
            self.pins[index].as_deref().unwrap()
        })
    }
    fn newest_first(&self) -> impl Iterator<Item = Input> + '_ {
        self.records().flat_map(|r| {
            std::iter::once(r.input).chain(r.moves_before.iter().flat_map(|m| m.newest_first()))
        })
    }
}
