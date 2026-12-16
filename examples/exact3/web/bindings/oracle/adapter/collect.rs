pub(crate) struct Stops(Rc<[u32]>, Rc<[u64]>);

impl Stops {
    pub(crate) fn collect(plan: &Plan, map: &contract::SourceMap, entry: &Path) -> Self {
        let (slots, delivered, bindings, actions, writes) = writer_loans(plan);
        let mut index = vec![0; 3 * slots.len() + writes.len() + 1];
        loop {
            let n = crate::web_k::web_bindings_writers(
                &plan.code, &slots, &delivered, &bindings, &actions, &writes, &mut index,
            )
            .unwrap();
            if n == -1 {
                index.resize(crate::web_k::next_capacity(index.len()).expect("binding output exceeds K slice length"), 0);
                continue;
            }
            index.truncate(n.try_into().unwrap());
            break;
        }
        let mut sources = Sources::new(map, entry);
        let mut rows = Vec::new();
        let mut bits = Vec::new();
        let mut rest = index.as_slice();
        while !rest.is_empty() {
            let (head, tail) = rest.split_at(3);
            let (stores, tail) = tail.split_at(head[2] as usize);
            let id = SlotsId(head[0] as u32);
            let at = bits.len().try_into().unwrap();
            let reason = match prove(plan, id, head[1] != 0, stores, &mut sources) {
                Ok(values) => {
                    bits.extend(values.iter().map(|v| v.to_bits()));
                    0
                }
                Err(e) => 1 + e as u32,
            };
            rows.extend([id.0, reason, at, bits.len().try_into().unwrap()]);
            rest = tail;
        }
        Self(rows.into(), bits.into())
    }

    pub(super) fn for_binding(
        &self,
        plan: &Plan,
        code: Code,
        continuous: bool,
    ) -> Result<Option<Rc<[f64]>>, String> {
        let numeric = plan
            .resources
            .iter()
            .map(|r| (plan.type_(r.ty).kind == TypeKind::Number) as u8)
            .collect::<Vec<_>>();
        let mut dst = [0; 16];
        let n = crate::web_k::web_bindings_stop_lookup(
            plan.code(code),
            continuous,
            &numeric,
            &self.0,
            &self.1,
            &mut dst,
        )
        .unwrap();
        match n {
            0 => Ok(None),
            1..=16 => Ok(Some(
                dst[..n as usize]
                    .iter()
                    .copied()
                    .map(f64::from_bits)
                    .collect(),
            )),
            -7..=-1 => Err([
                Refusal::Writer,
                Refusal::Arms,
                Refusal::Delivery,
                Refusal::Persisted,
                Refusal::Instance,
                Refusal::Initializer,
                Refusal::Limit,
            ][(-1 - n) as usize]
                .message()),
            _ => panic!("invalid proof table reply {n}"),
        }
    }
}
