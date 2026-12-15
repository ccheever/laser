// Included as a child of paint in both scratch copies. All decisions
// under comparison use the crate's ordinary private interfaces.
use super::*;
use crate::{baked, vocab::StyleId, Links, StyleUnit, StyleValue, SCALAR_STYLES};
use exact_core::{
    scene_delta::Field,
    style_ir::{literal::Literal, StylePropId as P},
    CoreSession,
};
use exact_plan::{asm::Asm, builder::PlanBuilder, BindingsRow, Value};
fn parser(_: &Plan, _: &BindingsRow, v: &Value) -> Option<Declaration> {
    Some(match v.as_str()? {
        "red" => Declaration::Paint(PaintOp::background([41, 52])),
        "palette" => Declaration::Palette(vec![[41, 52, 1]].into()),
        "shadow" => Declaration::Shadows(ShadowList::new(
            vec![ShadowLayer {
                geometry: [1; 4],
                colour: ShadowColour::Fixed(42),
                inset: true,
            }]
            .into(),
        )),
        "animation" => Declaration::KeyframeAnims(AnimList::new(vec![].into(), true)),
        "typed" => Declaration::Set(StyleValue::Length(123)),
        "clear" | "unset" => Declaration::Clear,
        "dark" => Declaration::PlaceholderColour([0xff0000ff, 0x000000ff]),
        "green" => Declaration::PlaceholderColour([0xff0000ff, 0x00ff00ff]),
        _ => return None,
    })
}
const DYNAMIC: PaintUnit = dynamic_bound_with::<0>();
const UNIT: StyleUnit = StyleUnit {
    parse: parser,
    baked: Some(baked::prepare),
    paint: Some(&DYNAMIC),
    ..SCALAR_STYLES
};
// Keep each guarded expression nonliteral and put it on a regional node.
// Both sides are enumerated by the production guarded-forms walker.
fn alternatives(b: &mut PlanBuilder, id: StyleId, left: &str, right: &str) -> BindingsRow {
    let mut branch = Asm::new();
    let alt = branch.label();
    let end = branch.label();
    branch
        .bool(true)
        .jump_if_false(alt)
        .str(b.str(left))
        .jump(end)
        .place(alt)
        .str(b.str(right))
        .place(end);
    BindingsRow {
        kind: BindingKind::Style,
        id: id as u16,
        expr: b.code(branch),
        written: false,
    }
}

fn guarded_tables(links: Links) {
    let mut b = PlanBuilder::new(0, 0);
    let margin = alternatives(&mut b, StyleId::MarginLeft, "unset", "clear");
    let placeholder = alternatives(&mut b, StyleId::PlaceholderColor, "dark", "green");
    let subject = b.constant(&Value::Bool(true));
    let arm = b
        .region(
            exact_plan::RegionKind::Each,
            None,
            None,
            0,
            subject,
            subject,
            1,
        )
        .1[0];
    b.node(0, None, Some(arm), 0, &[margin, placeholder], &[], None);
    let p = b.plan();
    // Without a baked link, admission of a parsed clear depends on
    // whether the original spelling is a scalar clear keyword.
    let scalar_only = StyleUnit {
        baked: None,
        ..UNIT
    };
    let table = baked::prepare(p, links).unwrap();
    let rows = (BOUND.prepare)(p, parser, None, None).unwrap();
    for word in ["unset", "clear"] {
        let admitted = baked::region_value(
            p,
            &margin,
            P::MARGIN_LEFT,
            &Value::str(word),
            Some(&scalar_only),
        );
        let stored = table.clears(P::MARGIN_LEFT, false, Literal::Str(word));
        println!("guarded {word} {admitted:?} {stored}");
    }
    for word in ["dark", "green", "missing"] {
        let id = rows.regional_choice(p, 0, placeholder.id, Literal::Str(word));
        println!("placeholder {word} {id:?}");
    }
}

pub fn observe(mut links: Links) {
    links.styles = Some(&UNIT);
    guarded_tables(links);
    let mut b = PlanBuilder::new(0, 0);
    let mut a = Asm::new();
    a.load_item(0);
    let expr = b.code(a);
    let open = BindingsRow {
        kind: BindingKind::Style,
        id: StyleId::BackgroundColor as u16,
        expr,
        written: false,
    };
    let closed = BindingsRow {
        expr: b.constant(&Value::str("red")),
        ..open
    };
    let guarded = alternatives(&mut b, StyleId::BackgroundColor, "red", "palette");
    let ty = BindingsRow {
        id: StyleId::MarginLeft as u16,
        ..open
    };
    let mut bindings = vec![closed];
    for (id, word) in [(1, "palette"), (2, "shadow"), (3, "animation")] {
        bindings.push(BindingsRow {
            id,
            expr: b.constant(&Value::str(word)),
            ..open
        });
    }
    b.node(0, None, None, 0, &bindings, &[], None);
    let subject = b.constant(&Value::Bool(true));
    let arm = b
        .region(
            exact_plan::RegionKind::Each,
            None,
            None,
            1,
            subject,
            subject,
            1,
        )
        .1[0];
    b.node(
        0,
        None,
        Some(arm),
        0,
        &[open, BindingsRow { id: 60, ..open }, ty],
        &[],
        None,
    );
    b.node(0, None, Some(arm), 1, &[guarded], &[], None);
    let plan = crate::PlanRef::new(b.plan().clone());
    let p = &*plan;
    let fixed = (FIXED.prepare)(p, parser, None, None).unwrap();
    let dynamic = (DYNAMIC.prepare)(p, parser, None, None).unwrap();
    let mut core = CoreSession::new(1);
    let id = core.turn(|turn| turn.create_text("paint")).unwrap();
    let text = core.reader().get(id).unwrap();
    let reader = Reader {
        core: &core,
        windows: None,
        paint: Some(&fixed),
    };
    println!(
        "windows {:?} {:?}",
        reader.list_generation(id),
        reader.list_total_count(id)
    );
    let x = reader.paint(0, &text, [30., 40.]).unwrap();
    println!(
        "static {:?} {:?} {:?} {:?}",
        x.background, x.symbol_palette, x.shadows, x.exit_anims
    );
    let op = PaintOp::background([29, 43]);
    println!("scalar {:?}", scalar_probe(op, &text));
    let dyn_choice = (DYNAMIC.bind.unwrap())(p, &open, parser).unwrap();
    for (mount, rows) in [(0, None), (1, Some(&fixed)), (2, Some(&dynamic))] {
        for (ord, v) in [
            (158, Value::Option(None)),
            (60, Value::str("none")),
            (179, Value::str("12% 0")),
            (60, Value::str("bad")),
            (open.id, Value::str("red")),
        ] {
            let mut journal = Vec::new();
            let r = core.turn(|turn| {
                dyn_choice.publish(
                    p,
                    rows,
                    turn,
                    id,
                    Field::HostStyle(ord),
                    &v,
                    &mut journal,
                    17,
                )
            });
            println!("publish {mount} {ord} {r:?} {journal:?}");
        }
    }
    let choice = (BOUND.bind.unwrap())(p, &guarded, parser).unwrap();
    for s in ["red", "blue"] {
        let r = core.turn(|turn| {
            choice.publish(
                p,
                None,
                turn,
                id,
                Field::HostStyle(open.id),
                &Value::str(s),
                &mut Vec::new(),
                0,
            )
        });
        println!("closed {s} {r:?}");
    }
    for (ord, word) in [(open.id, "red"), (60, "1px")] {
        let r =
            core.turn(|turn| dynamic.publish_host_style(p, 1, ord, &Value::str(word), turn, id));
        println!("regional {ord} {r:?}");
    }
    let reader = Reader {
        core: &core,
        windows: None,
        paint: Some(&dynamic),
    };
    let view = reader
        .paint(1, &core.reader().get(id).unwrap(), [1., 2.])
        .unwrap();
    println!("dynamic {:?} {:?}", view.background, view.translate);
    let region = baked::region_value(p, &ty, P::MARGIN_LEFT, &Value::Number(12.), Some(&UNIT));
    println!("region {region:?}");
    #[cfg(cp_adapter)]
    baked::check_pool();
    let mounted = baked::mount_operands(&plan, links, true).unwrap();
    let v = mounted.values().unwrap();
    println!(
        "lookup {:?} {} {:?}",
        v.get(P::MARGIN_LEFT, false, Literal::Str("typed")),
        v.clears(P::MARGIN_LEFT, false, Literal::Str("clear")),
        v.paint(1, open.id, Literal::Str("red"))
    );
}
#[cfg(not(cp_adapter))]
fn scalar_probe(op: PaintOp, row: &exact_core::scene_delta::TextNode) -> Option<[u32; 2]> {
    let Op::Scalar(o) = Op::from(Declaration::Paint(op))? else {
        return None;
    };
    let mut out = PaintInputs::default();
    (o.apply)(
        &mut out,
        o.value,
        o.index,
        Basis {
            size: [0., 0.],
            row,
        },
    );
    Some(out.background)
}
#[cfg(cp_adapter)]
fn scalar_probe(op: PaintOp, _: &exact_core::scene_delta::TextNode) -> Option<[u32; 2]> {
    let words = Payloads::new(0).encode(&Declaration::Paint(op));
    if !k::cp_paint_valid_op(&words, 0).unwrap() {
        return None;
    }
    let mut change = [0; 4];
    assert_eq!(
        k::cp_paint_apply(&words[1..], 0, 0, 0, &mut change).unwrap(),
        0
    );
    Some([change[2], change[3]])
}
