#[derive(Default)]
pub(super) struct IdSlots {
    rows: Vec<u32>,
    text: Vec<u8>,
}
impl IdSlots {
    pub(super) fn new(compiled: &Compiled<'_>, files: &SourceFiles<'_>) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let data = DomainInputs::read(compiled, files, |p| p.as_os_str().as_bytes());
        let derives = edit_derives(compiled.plan);
        let mut rows = vec![0; 64];
        loop {
            let n = k::ses_edit_domains(
                &data.slots,
                &data.writes,
                &data.states,
                &data.strings,
                &derives,
                &data.text,
                &compiled.plan.code,
                &mut rows,
            )
            .unwrap();
            if n == -2 {
                assert!(rows.len() < u32::MAX as usize);
                rows.resize(rows.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            rows.truncate(n.try_into().unwrap());
            return Self {
                rows,
                text: data.text,
            };
        }
    }
}

impl Compiled<'_> {
    fn id_excludes(&self, expr: exact_plan::Code, id: &str, slots: &IdSlots) -> bool {
        let (op, operand, name) = match self.value_instruction(expr) {
            Some(ins) => {
                let arg = u32::try_from(ins.args[0]).unwrap_or_default();
                let text = match ins.op {
                    Opcode::Str => self.plan.str(exact_plan::StrId(arg)),
                    _ => "",
                };
                (ins.op as u32, arg, text)
            }
            None => (u32::MAX, 0, ""),
        };
        k::ses_edit_id_excludes(
            op,
            operand,
            name.as_bytes(),
            id.as_bytes(),
            &slots.text,
            &slots.rows,
        )
        .unwrap()
    }
}
