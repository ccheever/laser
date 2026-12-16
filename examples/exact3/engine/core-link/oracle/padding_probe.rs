pub fn padding_test(id: u16, code: &[u8], refuse: bool) -> (bool, Vec<u32>, Vec<u32>) {
    use exact_plan::{BindingKind, Code};
    use std::cell::RefCell;
    thread_local! {static READ:RefCell<Vec<u32>>=RefCell::new(Vec::new());}
    fn parse(_: &Plan, _: &BindingsRow, v: &Value) -> Option<Declaration> {
        let n = v.as_str()?.parse::<u32>().unwrap();
        READ.with(|seen| seen.borrow_mut().push(n));
        match n {
            1 => Some(Declaration::Set(StyleValue::Math(7))),
            2 => Some(Declaration::Set(StyleValue::Inset(
                exact_core::style_ir::InsetLength {
                    edge: 0,
                    adjustment: 0,
                },
            ))),
            3 => Some(Declaration::Clear),
            _ => None,
        }
    }
    let mut p = Plan::default();
    for name in ["0", "1", "2", "3"] {
        p.strings.push(name);
    }
    p.code.to_mut().extend_from_slice(code);
    let b = BindingsRow {
        kind: BindingKind::Style,
        id,
        expr: Code {
            offset: 0,
            len: code.len() as u32,
        },
        written: true,
    };
    let mut arms = Vec::new();
    let ok = open_padding(&p, &b, parse, &mut |v, _| {
        arms.push(v.as_str()?.parse().unwrap());
        (!refuse).then_some(())
    })
    .is_some();
    (ok, READ.with(|seen| seen.take()), arms)
}
