#[derive(Default)]
struct DomainInputs {
    slots: Vec<u32>,
    writes: Vec<u32>,
    states: Vec<u32>,
    strings: Vec<u32>,
    text: Vec<u8>,
}
impl DomainInputs {
    fn append(&mut self, bytes: &[u8]) -> [u32; 2] {
        let span = [
            self.text.len().try_into().unwrap(),
            bytes.len().try_into().unwrap(),
        ];
        self.text.extend_from_slice(bytes);
        span
    }
    fn string(&mut self, text: &str) {
        let span = self.append(text.as_bytes());
        self.strings.extend(span);
    }
    fn read(
        compiled: &Compiled<'_>,
        files: &SourceFiles<'_>,
        path_bytes: fn(&Path) -> &[u8],
    ) -> Self {
        let mut data = Self::default();
        for name in compiled.plan.strings.iter() {
            data.string(name)
        }
        for w in &compiled.plan.writes {
            data.writes.push(w.slot.0)
        }
        for slot in &compiled.plan.slots {
            data.slots
                .extend([u32::from(slot.late), u32::from(slot.persist)]);
            if let Some((path, at)) = compiled.map.declared(compiled.plan.str(slot.name)) {
                let key = data.append(path_bytes(path));
                data.slots.extend(key);
                data.slots.extend([at.line, at.col]);
            } else {
                data.slots.extend([u32::MAX, 0, 0, 0]);
            }
            data.slots.extend([slot.init.offset, slot.init.len]);
        }
        for (path, (_, source)) in files.iter() {
            let key = data.append(path_bytes(path));
            for component in source.components.iter().chain(&source.members) {
                for state in &component.states {
                    data.states.extend(key);
                    data.states.extend([state.span.line, state.span.col]);
                    if let Expr::Typed(_, contract_syntax::TypeExpr::Enum(values, _), _) =
                        &state.expr
                    {
                        data.states.extend([
                            u32::try_from(data.strings.len() / 2).unwrap(),
                            values.len().try_into().unwrap(),
                        ]);
                        for text in values {
                            data.string(text)
                        }
                    } else {
                        data.states.extend([0, u32::MAX]);
                    }
                }
            }
        }
        data
    }
}
