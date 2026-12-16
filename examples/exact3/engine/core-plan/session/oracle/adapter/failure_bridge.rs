impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn failure_for_view(&self, index: usize, snapshot: bool) -> Option<(FailureTarget, &str)> {
        let mut result = None;
        self.failure_views(u32::from(snapshot), index, |_, target, text| result = Some((target, text)));
        result
    }

    fn failure_views<'a>(&'a self, mode: u32, at: usize, mut emit: impl FnMut(usize, FailureTarget, &'a str)) {
        use exact_core_eval::ResourcePart::{Failed, FailedMore, FailureMore};
        let state = self.state.as_ref();
        let data = state.and_then(|s| s.data.as_ref());
        let message = |cell: usize| {
            let Value::Option(Some(inner)) = &state?.graph.slots.get(cell)?.value else { return None };
            let Value::Record(fields) = inner.as_ref() else { return None };
            fields.get(1)?.as_str()
        };
        let mut cursor = [0; 4];
        let mut reply = 0;
        let mut text = None;
        let mut readers = None;
        let mut start = 0;
        loop {
            let code = port::native::ffi::cp_session_failure_step(
                mode, DATA, state.is_some(), data.is_some(), self.plan.resources.len() as u64,
                at as u64, start, readers.as_deref().unwrap_or(&[]), reply, &mut cursor,
            ).unwrap();
            let index = cursor[1] as usize;
            reply = 2;
            match code {
                1 => {
                    let failed = |part| state.unwrap().graph.slots
                        .get(data.unwrap().cell(index, part))
                        .is_some_and(|s| s.value == Value::Bool(true));
                    let linked = SELECT & crate::PAGINATED != 0;
                    let pages = self.plan.pagination(exact_plan::ResourcesId(index as u32)).is_some();
                    let more = linked && pages && failed(FailedMore);
                    reply = 1 + self.port.failure_target(failed(Failed), linked, pages, more, mode == 1) as u32;
                }
                2 => {
                    start = state.unwrap().mutation_start.try_into().expect("graph size");
                    readers.get_or_insert_with(|| data.unwrap().failure_readers().iter()
                        .map(|&id| u32::try_from(id).expect("reader index")).collect::<Vec<_>>());
                }
                3..=6 => {
                    text = match code {
                        3 => message(cursor[3] as usize),
                        4 => data.unwrap().failure_message(index),
                        5 => message(data.unwrap().cell(index, FailureMore)),
                        _ => Some("failed"),
                    };
                    if text.is_none() { reply = 1; }
                }
                7 => {
                    let target = match cursor[2] {
                        1 => FailureTarget::Head(index),
                        2 => FailureTarget::Tail(index),
                        _ => unreachable!(),
                    };
                    emit(index, target, text.take().unwrap());
                }
                8 => return,
                _ => panic!("failure request {code}"),
            }
        }
    }
}
