fn packed(value: Inputs) -> u64 {
    let own = value.0;
    let flags = own.positioned as u64
        | ((own.stacks as u64) << 1)
        | ((own.policy as u64) << 2)
        | ((own.outside as u64) << 3)
        | ((own.z.is_some() as u64) << 7)
        | ((value.1 as u64) << 8);
    (flags << 32) | u64::from(own.z.unwrap_or(0) as u32)
}

pub fn visit(tree: &mut Stacking, id: u32, seed: u32) -> u64 {
    let mut own = Own::default();
    match seed >> 28 {
        0 => own.outside = true,
        1 => own.positioned = true,
        2 => {
            own.stacks = true;
            own.policy = true;
        }
        3..=6 => {
            own.z = Some([0, -3, Z_MAX, -Z_MAX][(seed & 3) as usize]);
            own.stacks = true;
        }
        _ => (),
    }
    let input = Inputs(own, seed & 4 != 0);
    tree.visit(id, input);
    packed(input)
}

pub fn observation(core: &Reader<'_>, row: &TextNode, site: Site, button: bool) {
    let value = Inputs::read(core, row, site, button);
    assert_eq!(packed(value), stack_input(core, row, site, button));
    let facts = with_facts(core, row, site, button,
        |_, tag| if tag.is_some() { 2 } else { 1 },
        |all| serde_json::json!(all));
    println!(
        "{}",
        serde_json::json!(["read", facts, packed(value), value.has_effect()])
    );
}

pub fn retained() {
    let counter = Written::default();
    let mut map = Retained::new(&counter);
    let mut log = Vec::new();
    for (n, &(slot, generation, erase)) in [
        (9, 2, false),
        (1, 0, false),
        (9, 2, false),
        (9, 1, false),
        (9, 3, true),
        (1, 0, true),
        (9, 1, true),
        (9, 2, true),
    ]
    .iter()
    .enumerate()
    {
        let id = exact_core::SlotId { slot, generation };
        let input = Inputs(
            Own {
                positioned: n % 3 != 0,
                ..Default::default()
            },
            n % 2 == 1,
        );
        if erase {
            map.remove(&id);
        } else {
            map.insert(id, input);
        }
        let copy = map.clone();
        let get = copy.get(&id).map(|v| packed(*v)).unwrap_or(u64::MAX);
        log.push(serde_json::json!([
            u64::from(generation) << 32 | u64::from(slot),
            packed(input),
            erase,
            get,
            copy.inputs.len(),
            counter.get(),
            map.is_empty(),
            copy == map
        ]));
    }
    println!("{}", serde_json::json!(["retained", log]));
}

pub fn read_requests() {
    for kind in 0..=255 {
        let outside = NodeType::from_wire(kind as _)
            .is_some_and(|node| node.is_metadata() || node.is_svg_element());
        assert_eq!(k::ce_stack_extra(kind, false, b"").unwrap(), if outside { 0 } else { 1 });
        for tag in ["", "dialog", "DIALOG", "dialog\0", "é"] {
            let expected = if outside || tag == "dialog" { 0 } else { 2 };
            assert_eq!(k::ce_stack_extra(kind, true, tag.as_bytes()).unwrap(), expected);
        }
    }
}
