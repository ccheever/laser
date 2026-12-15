use exact_core::style_ir::{literal::Literal, StylePropId as P};
use exact_core_plan::{
    baked,
    paint::{dynamic_bound_with, PaintOp, BOUND, FIXED},
    vocab::StyleId,
    Declaration as D, Links, StyleColumn, StyleUnit, StyleValue as V, SCALAR_STYLES,
};
use exact_plan::{builder::PlanBuilder, BindingKind, BindingsRow, Plan, Value};

fn parse(_: &Plan, _: &BindingsRow, v: &Value) -> Option<D> {
    match v.as_str()? {
        "palette" => Some(D::Palette(
            vec![[0xff0000ff, 0x80ff0000, u32::MAX]; 4].into(),
        )),
        "red" => Some(D::Paint(PaintOp::background([0xff0000ff; 2]))),
        "unset" | "UNSET" | "" => Some(D::Clear),
        "1em" => Some(D::Set(V::Length(1024))),
        _ => None,
    }
}
pub(super) const LINKS: Links = Links {
    product: None,
    clipboard: None,
    opcodes: exact_core_eval::supports,
    property_mask: 0,
    style_column: Some(StyleColumn::Web),
    body: exact_core_eval::lower,
    run: None,
    layout: None,
    styles: Some(&StyleUnit {
        parse,
        ..SCALAR_STYLES
    }),
    routes: None,
    regions: None,
    clips: None,
    data: None,
    fetches: None,
    theme: None,
    columns: None,
    native: None,
};
pub fn emit() {
    for forest in [false, true] {
        let mut builder = PlanBuilder::new(0, 0);
        let expr = builder.constant(&Value::str("red"));
        let row = BindingsRow {
            kind: BindingKind::Style,
            id: StyleId::BackgroundColor as u16,
            expr,
            written: false,
        };
        let arm = if forest {
            let subject = builder.constant(&Value::Bool(true));
            let key = builder.constant(&Value::Number(0.));
            Some(
                builder
                    .region(exact_plan::RegionKind::Each, None, None, 0, subject, key, 1)
                    .1[0],
            )
        } else {
            None
        };
        builder.node(0, None, arm, 0, &[row], &[], None);
        for id in [0, 1] {
            let keys = [exact_plan::BindingsId(id)].into_iter().collect();
            println!(
                "forest\t{}\t{id}\t{}",
                forest as u32,
                baked::mounts_any(builder.plan(), &keys)
            );
        }
    }
    for words in [
        vec![],
        vec!["red"],
        vec!["palette"],
        vec!["palette", "unset"],
        vec!["red", "unset"],
        vec!["unset", "red"],
        vec!["red", "other"],
        vec!["unset"],
    ] {
        let mut builder = PlanBuilder::new(0, 0);
        let mut bindings = Vec::new();
        for word in &words {
            bindings.push(BindingsRow {
                kind: BindingKind::Style,
                id: StyleId::BackgroundColor as u16,
                expr: builder.constant(&Value::str(word)),
                written: false,
            });
        }
        builder.node(0, None, None, 0, &bindings, &[], None);
        let plan = builder.plan();
        let inputs = words
            .iter()
            .map(|w| match *w {
                "palette" => "3",
                "red" => "0",
                "unset" => "1",
                _ => "2",
            })
            .collect::<String>();
        for (i, unit) in [FIXED, BOUND, dynamic_bound_with::<0>()]
            .into_iter()
            .enumerate()
        {
            let found = (unit.prepare)(plan, parse, None, None).is_some();
            println!("prepare\t{i}\t{inputs}\t{found}");
        }
    }
    for (i, word) in ["", "unset", "UNSET", "1em", "unsupported"]
        .iter()
        .enumerate()
    {
        for written in [false, true] {
            let mut builder = PlanBuilder::new(0, 0);
            let row = BindingsRow {
                kind: BindingKind::Style,
                id: StyleId::MarginLeft as u16,
                expr: builder.constant(&Value::str(word)),
                written,
            };
            builder.node(0, None, None, 0, &[row], &[], None);
            for (guarded, prepare) in [
                (false, baked::prepare as baked::Prepare),
                (true, baked::prepare_guarded),
            ] {
                let table = prepare(builder.plan(), LINKS);
                let mut results = [0; 2];
                for (j, key) in [false, true].into_iter().enumerate() {
                    if let Some(t) = table.as_ref() {
                        if let Some(V::Length(n)) = t.get(P::MARGIN_LEFT, key, Literal::Str(word)) {
                            results[j] = n;
                        }
                        if t.clears(P::MARGIN_LEFT, key, Literal::Str(word)) {
                            results[j] = 1;
                        }
                    }
                }
                println!(
                    "mounted\t{i}\t{}\t{guarded}\t{}\t{}\t{}",
                    written as u32,
                    table.is_some(),
                    results[0],
                    results[1]
                );
            }
        }
    }
}
