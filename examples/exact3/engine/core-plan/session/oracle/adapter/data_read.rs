impl<const DATA: bool> Image<'_, DATA> {
    fn data_read(&mut self, kind: u32, index: usize, part: Option<exact_core_eval::ResourcePart>, pc: usize)
        -> Result<Value, Trap>
    {
        use port::native::ffi as k;
        let mut cursor = [0; 3];
        let mut op = k::cp_session_data_read(kind, DATA, self.state.data.is_some(), &mut cursor).unwrap();
        let mut value = None;
        let mut trap = None;
        let mut aggregate = None;
        loop {
            let mut cell = cursor[2] as usize;
            let response = match op {
                1 | 2 => {
                    cell = data::mutation_cell(self.state.mutation_start, index, op == 2);
                    1
                }
                3 => {
                    let source = self.state.failure_cell(index);
                    cell = source.unwrap_or(0);
                    u32::from(source.is_some())
                }
                4 => {
                    cell = self.state.data.as_ref().unwrap().cell(index, part.unwrap());
                    1
                }
                5 => {
                    let stored = self.state.graph.slots.get(cell);
                    let staged = self.changes.value(cell);
                    value = match self.reads.slot(cell, false, false, stored.is_some(), staged.is_some(), false) {
                        2 => Some(stored.unwrap().value.clone()),
                        4 => Some(staged.unwrap().clone()),
                        8 => None,
                        code => panic!("read status {code}"),
                    };
                    match &value {
                        None => 0,
                        Some(Value::Option(Some(_))) => 2,
                        Some(_) => 1,
                    }
                }
                6 => match self.slot(SlotsId(cell as u32), pc) {
                    Ok(v) => { value = Some(v); 1 }
                    Err(e) => { trap = Some(e); 0 }
                },
                7 => {
                    aggregate = self.state.data.as_ref().unwrap().aggregate(
                        index, self.questions.and_then(|q| q.get(&index)),
                    ).cloned();
                    u32::from(aggregate.is_some())
                }
                8 => return Err(Trap::Malformed {pc}),
                9 => return Err(trap.unwrap()),
                10 => return Ok(value.unwrap()),
                11 | 12 => return Ok(Value::Bool(op == 12)),
                13 => return Ok(aggregate.unwrap()),
                _ => panic!("invalid image read {op}"),
            };
            op = k::cp_session_data_answer(op, response, cell as u64, &mut cursor).unwrap();
        }
    }
}
