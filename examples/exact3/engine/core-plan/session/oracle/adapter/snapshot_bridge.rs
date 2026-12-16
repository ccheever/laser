struct SnapshotLoan {
    flags: u64,
    value: Value,
    message: Option<String>,
    page: [Value; exact_core_data::PAGE_CELLS],
}

impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn snapshot_view(&self, kind: u32, name: &str) -> Option<SnapshotLoan> {
        use exact_core_eval::ResourcePart::{Pending, Current, HasMore};
        let state = self.state.as_ref();
        let data = state.and_then(|s| s.data.as_ref());
        let mut start = state.map_or(0, |s| s.mutation_start as u64);
        let mut index = 0;
        let mut cursor = [0; 4];
        let mut reply = 0;
        let mut view = SnapshotLoan {
            flags: 0, value: Value::NONE, message: None,
            page: core::array::from_fn(|_| Value::NONE),
        };
        loop {
            let code = port::native::ffi::cp_session_snapshot_step(
                kind, DATA, state.is_some(), data.is_some(), start, index, reply, &mut cursor,
            ).unwrap();
            reply = 2;
            match code {
                0 => return None,
                1..=3 => {
                    let row = match code {
                        1 => self.port.named(name, self.plan.resources.iter().map(|r| (self.plan.str(r.name), false))),
                        2 => self.port.named(name, self.plan.mutations.iter().map(|r| (self.plan.str(r.name), false))),
                        _ => self.port.named(name, self.plan.resource_pages.iter().map(|r|
                            (self.plan.str(self.plan.resource(r.resource).name), false))),
                    };
                    if let Some(i) = row { index = i; } else { reply = 1; }
                }
                4 | 5 | 8 | 9 => {
                    let cell = match code {
                        4 => data.unwrap().cell(index as usize, Pending),
                        5 => data.unwrap().cell(index as usize, Current),
                        _ => cursor[2] as usize,
                    };
                    match state.unwrap().graph.slots.get(cell) {
                        None => reply = 1,
                        Some(slot) if code == 9 => view.value = slot.value.clone(),
                        Some(slot) if slot.value == Value::Bool(true) => reply = 3,
                        Some(_) => (),
                    }
                }
                6 => match self.resource_value(index as usize) {
                    None => reply = 1,
                    Some(v) => view.value = v.clone(),
                },
                7 => {
                    view.message = self.failure_for_view(index as usize, true).map(|(_, m)| m.to_owned());
                    if view.message.is_none() { reply = 1; }
                }
                10 => {
                    let id = self.plan.resource_pages[index as usize].resource;
                    start = data.unwrap().cell(id.0 as usize, HasMore) as u64;
                }
                11 => view.page[cursor[3] as usize] =
                    state.unwrap().graph.slots[cursor[2] as usize].value.clone(),
                12 | 14 => {
                    view.flags = cursor[1];
                    if code == 14 { view.value = Value::NONE; }
                    return Some(view);
                }
                _ => panic!("snapshot request {code}"),
            }
        }
    }
}
