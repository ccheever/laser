use super::*;
use exact_plan::{BindingsRange, Code, Opcode};

fn push_binding(p: &mut Plan, id: usize, kind: BindingKind, key: u16, v: Value) {
    let mut op = vec![];
    if let Some(s) = v.as_str() {
        let index = p.strings.len() as u32;
        p.strings.push(s);
        op.push(Opcode::Str as u8);
        op.extend(index.to_le_bytes());
    } else if let Value::Number(n) = v {
        op.push(Opcode::Number as u8);
        op.extend(n.to_le_bytes());
    } else if let Value::Bool(flag) = v {
        op.extend([Opcode::Bool as u8, flag as u8]);
    }
    op.push(Opcode::Return as u8);
    let expr = Code {
        offset: p.code.len() as u32,
        len: op.len() as u32,
    };
    p.code.to_mut().extend(op);
    let mut bindings = p
        .node(NodesId(id as u32))
        .bindings
        .iter()
        .map(|b| p.binding(b))
        .collect::<Vec<_>>();
    bindings.push(BindingsRow {
        kind,
        id: key,
        written: true,
        expr,
    });
    p.nodes.to_mut()[id].bindings = BindingsRange {
        start: p.bindings.len() as u32,
        len: bindings.len() as u32,
    };
    p.bindings.to_mut().extend(bindings);
}

#[test]
fn list_boundaries() {
    use crate::tests::DYNAMIC;
    use BindingKind::{Prop, Style};
    use StyleId::*;
    use Value::{Bool, Number};
    let src = include_str!("../../tests/fixtures/row-estimate.contract");
    let mut seed = Plan::decode(&contract::compile(src).unwrap().encode()).unwrap();
    let port = seed
        .nodes
        .iter()
        .position(|n| n.node_type == NodeType::List as u8)
        .unwrap();
    let row = seed.nodes.iter().position(|n| n.arm.is_some()).unwrap();
    assert_ne!(port, row);
    let check = |p: &Plan| harvest::<{ u32::MAX }>(p, DYNAMIC, AdmissionHost::Portable);
    for node in [port, row] {
        seed.nodes.to_mut()[node].bindings = Default::default();
    }
    seed.bindings.to_mut().clear();
    let mut window = seed.clone();
    push_binding(
        &mut window,
        port,
        Prop,
        PropId::Virtualized as u16,
        Bool(true),
    );
    // Two windows share a reachable arm. Each seed has a different owner.
    let nested = r#"component App:
  state rows = range(2)
  view:
    list virtualized=true height=200:
      for i in rows key=i:
        list virtualized=true height=80:
          for j in rows key=j:
            view height=20
"#;
    let nested = Plan::decode(&contract::compile(nested).unwrap().encode()).unwrap();
    let mut filled = BTreeSet::new();
    let owners = window_arms(&nested, false, &mut filled);
    assert_eq!(owners, vec![Some(NodesId(0)), Some(NodesId(1))]);
    check(&nested);
    let mut eager = nested.clone();
    eager.nodes.to_mut()[1].bindings = Default::default();
    assert_eq!(
        window_arms(&eager, false, &mut filled),
        vec![Some(NodesId(0)); 2]
    );
    check(&eager);

    // Keep the compiled handler while changing the owning list to eager.
    for event in ["reachstart", "reachend"] {
        let doc = src
            .replace(
                "  view:\n",
                "  state edges = 0\n  action reached:\n    edges = edges + 1\n  view:\n",
            )
            .replace(
                "virtualized=true",
                &format!("virtualized=true {event}=reached"),
            );
        let mut plan = Plan::decode(&contract::compile(&doc).unwrap().encode()).unwrap();
        assert_eq!(plan.node(NodesId(port as u32)).handlers.len, 1);
        check(&plan);
        plan.nodes.to_mut()[port].bindings = Default::default();
        check(&plan);
    }
    for n in [0., 1., 1.5, 64., 65., -1., f64::INFINITY, f64::NAN] {
        let mut p = window.clone();
        push_binding(
            &mut p,
            port,
            Prop,
            PropId::InitialItemCount as u16,
            Number(n),
        );
        check(&p);
    }
    for n in [
        -1.,
        0.,
        1. / 64.,
        1. / 128.,
        32.,
        32.015625,
        256.,
        512.,
        1024.,
        2147483647. / 64.,
        33554432.,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ] {
        let mut p = window.clone();
        push_binding(
            &mut p,
            port,
            Prop,
            PropId::EstimatedItemHeight as u16,
            Number(n),
        );
        check(&p);
    }
    for word in ["0", "0px", "normal", "0%", "1%", "bad", "1px 5%"] {
        let mut p = window.clone();
        for key in [
            PaddingTop,
            PaddingLeft,
            PaddingRight,
            PaddingBottom,
            RowGap,
            ColumnGap,
        ] {
            push_binding(&mut p, port, Style, key as u16, Value::str(word));
        }
        push_binding(
            &mut p,
            port,
            Prop,
            PropId::ReachMargin as u16,
            Value::str(word),
        );
        check(&p);
        harvest::<{ u32::MAX }>(&p, DYNAMIC, AdmissionHost::AppKit);
    }
    let mut flex = window.clone();
    push_binding(&mut flex, row, Style, Display as u16, Value::str("flex"));
    let mut child = flex.node(NodesId(row as u32));
    child.parent = Some(NodesId(row as u32));
    child.bindings = Default::default();
    let leaf = flex.nodes.len();
    flex.nodes.to_mut().push(child);
    push_binding(&mut flex, leaf, Style, Height as u16, Value::str("30%"));
    check(&flex);
    push_binding(&mut flex, row, Style, Height as u16, Number(100.));
    check(&flex);
    for word in [
        "",
        "0e500%",
        "1e500%",
        "0.001%",
        "75%",
        "1.5%",
        "1.5px",
        "-0%",
        "21474836.47%",
    ] {
        let mut p = seed.clone();
        let mut n = child;
        n.parent = Some(NodesId(row as u32));
        p.nodes.to_mut().push(n);
        push_binding(&mut p, row, Style, Height as u16, Number(100.));
        push_binding(&mut p, leaf, Style, Height as u16, Value::str(word));
        check(&p);
    }
    for seed in [&window, &seed] {
        for (key, value) in [
            (Right, "1px"),
            (Top, "1px"),
            (Bottom, "2px"),
            (Left, "1px"),
            (Direction, "rtl"),
            (OverflowY, "visible"),
            (AlignContent, "center"),
            (AlignContent, "end"),
            (AlignContent, "flex-end"),
            (MarginTop, "1px"),
            (MarginBottom, "2px"),
            (BorderRadiusTopLeft, "2%"),
            (BorderRadiusTopRight, "3%"),
            (BorderRadiusBottomLeft, "4%"),
            (BorderRadiusBottomRight, "5%"),
        ] {
            let mut p = seed.clone();
            push_binding(&mut p, port, Style, key as u16, Value::str(value));
            check(&p);
        }
        for (key, value) in [
            (MarginTop, "-1px"),
            (MarginBottom, "1%"),
            (FlexBasis, "0px"),
            (PositionType, "absolute"),
            (MinHeight, "20%"),
            (PaddingTop, "0%"),
        ] {
            let mut p = seed.clone();
            push_binding(&mut p, row, Style, key as u16, Value::str(value));
            check(&p);
        }
        for k in [
            PropId::KeepMounted,
            PropId::ScrollRestoration,
            PropId::EstimatedItemWidth,
            PropId::ScrollStart,
            PropId::InitialItemCount,
            PropId::ReachMargin,
            PropId::ScrollFollowEnd,
        ] {
            let mut p = seed.clone();
            push_binding(&mut p, port, Prop, k as u16, Value::str("bad"));
            check(&p);
        }
        for t in [
            NodeType::Control,
            NodeType::TextInput,
            NodeType::View,
            NodeType::Image,
            NodeType::List,
        ] {
            let mut p = seed.clone();
            p.nodes.to_mut()[row].node_type = t as u8;
            push_binding(&mut p, port, Prop, PropId::ListRows as u16, Bool(true));
            push_binding(&mut p, port, Style, PaddingLeft as u16, Number(1.));
            if t == NodeType::List {
                push_binding(&mut p, row, Prop, PropId::Virtualized as u16, Bool(true));
            }
            check(&p);
            if t == NodeType::Control {
                push_binding(&mut p, row, Prop, PropId::Type as u16, Value::str("button"));
                check(&p);
            }
            for col in [StyleColumn::Ios, StyleColumn::Terminal] {
                harvest::<{ u32::MAX }>(&p, DYNAMIC.in_column(col), AdmissionHost::Portable);
            }
            for key in [PaddingRight, BoxSizing, FlexShrink, PaddingLeft] {
                push_binding(&mut p, row, Style, key as u16, Number(0.));
                check(&p);
            }
        }
    }
}
