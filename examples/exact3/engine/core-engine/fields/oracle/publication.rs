mod helpers {
    extern crate alloc;
    use exact_core::scene_delta::{StringProperty, TextNode};
    use exact_core::scene_names::HostRow;
    use exact_scene::{Item, Tables};
    include!(env!("CE_HELPERS"));
    pub fn order() -> Vec<u32> {
        let mut order = Order(Vec::new());
        exact_scene::each_side(&mut order);
        order.0
    }
}

fn node(
    strings: &[(exact_core::scene_delta::StringProperty, &str)],
    columns: &[(PropId, &str)],
) -> exact_core::scene_delta::TextNode {
    use exact_core::scene_delta::{
        columns::{Kind, Link},
        Operand,
    };
    const LINK: Link = link(|_, _| unreachable!());
    let mut s = exact_core::CoreSession::new(3);
    s.set_layout_factory(Some(exact_core_layout::driver_all_without_inline));
    let id = s
        .turn(|t| {
            let n = t.create_text("a")?;
            for &(field, value) in strings {
                t.set_string_property(n, field, value)?;
            }
            for &(id, value) in columns {
                t.set_column(&LINK, n, id as u16, Kind::Str, Some(Operand::Text(value)))?;
            }
            Ok(n)
        })
        .unwrap();
    s.reader().get(id).unwrap()
}

fn publication() {
    use exact_core::layout_seam::LayoutRefusalKey::*;
    use exact_core::scene_delta::StringProperty::*;
    use exact_core::scene_names::HostRow;
    use exact_core::CoreFault::*;
    use helpers::*;
    for (i, err) in [
        DivByZero,
        CycleDetected,
        InvalidPhase,
        StepBudgetExceeded,
        DepthBudgetExceeded,
        InvalidOpcode,
        UnsupportedOpcode,
        TypeMismatch,
        StackUnderflow,
        OutOfBounds,
        AllocationRefused,
        ResourceExhausted,
        InvalidPlan,
        MalformedRecord,
        MalformedStyle,
        IntegerOverflow,
        StaleSlot,
        StaleBase,
        BudgetExceeded,
        StaleScope,
    ]
    .into_iter()
    .enumerate()
    {
        println!("fault\t{i}\t0\t{}", fault(err));
    }
    for (i, reason) in [
        GridTrackLimit,
        WritingMode,
        PositionedBlockAlignment,
        UnlinkedFlex,
        UnlinkedGrid,
        UnlinkedInline,
        UnlinkedColumns,
        UnlinkedSolver,
        Space,
        Fragmentation,
        Length,
        Leaf,
        Node,
        FontRange,
    ]
    .into_iter()
    .enumerate()
    {
        println!("fault\t20\t{i}\t{}", fault(LayoutRefused(reason)));
    }
    let mut map = Keyed::default();
    for (op, n, k, o, back) in [
        (0, 4, 9, 3, false),
        (0, 0, 9, 0, false),
        (0, 1, 0, 2, false),
        (0, 4, u64::MAX, 0, false),
        (1, 1, 0, 0, false),
        (1, 8, 0, 0, false),
        (2, 5, 9, 3, true),
        (2, 4, 9, 4, false),
        (3, 0, 0, 0, true),
        (4, 5, 1, 1, false),
        (1, 5, 0, 0, false),
        (1, 0, 0, 0, false),
        (0, u32::MAX, 0, 0, false),
    ] {
        if op < 2 {
            map.put(n, (op == 0).then_some((k, o)));
        } else {
            let row = node(if back { &[(NavigationBack, "")] } else { &[] }, &[]);
            let host = HostRow {
                node: n,
                row,
                generation: 0,
                children: vec![],
                outlet: (op != 3).then_some(o),
                key: None,
            };
            map.walked_with_key(&host, (op != 4).then_some(k));
        }
        print!("key\t{op}\t{n}\t{k}\t{o}\t{back}\t{}", map.holds(n));
        let mut nodes = map.backs.clone();
        nodes.extend(map.nodes.keys().copied());
        for id in nodes {
            let bits =
                u32::from(map.backs.contains(&id)) + 2 * u32::from(map.nodes.contains_key(&id));
            let (key, outlet) = map.nodes.get(&id).copied().unwrap_or_default();
            assert!(bits & 2 == 0 || map.by_key[&key].contains(&id));
            print!("\t{id},{bits},{key},{outlet}");
        }
        println!();
    }
    for i in 0..8 {
        let mut props = vec![(
            SemanticTag,
            if i % 2 == 0 { "textarea" } else { "textarea!" },
        )];
        if i & 2 != 0 {
            props.push((NavigationKey, ""));
        }
        if i & 4 != 0 {
            props.push((NavigationBack, "back"));
        }
        let split = if i % 2 == 0 {
            "placeholder"
        } else {
            "placeholder!"
        };
        let row = node(&props, &[(PropId::NavigationSplit, split)]);
        println!(
            "nav\t{i}\t{split}\t{}\t{}\t{}",
            editor_flags(&row),
            is_split_placeholder(&row),
            navigates(&row)
        );
    }
    let ord = order();
    let mut rows = Vec::new();
    for t in [ord[2], ord[0], u32::MAX, ord[1], 0, ord[0], ord[2]] {
        for key in [u64::MAX, 1, 0] {
            rows.push(exact_scene::Removal::new(key, t));
        }
    }
    let pairs = |rs: &[exact_scene::Removal]| {
        rs.iter()
            .map(|r| format!("{},{}", r.table, r.key))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let original = pairs(&rows);
    sort_removals(&mut rows);
    println!(
        "sort\t{},{},{}\t{original}\t{}",
        ord[0],
        ord[1],
        ord[2],
        pairs(&rows)
    );
    let mut t = exact_scene::Tables::default();
    t.items.push(exact_scene::Item {
        node: Default::default(),
        children: vec![3, 4],
    });
    t.sides.texts.insert(3, (Default::default(), "é".into()));
    let (count, bytes) = extent(&t);
    println!(
        "extent\t{}\t{}\t{count}\t{bytes}",
        size_of::<exact_scene::Item>(),
        size_of::<(u64, exact_scene::Text, String)>()
    );
}
