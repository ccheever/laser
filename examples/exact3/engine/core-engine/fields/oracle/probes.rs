// Extra test in the scratch library. The original helper bodies in
// stock are taken from the pinned tree by probes.py.
#[test]
fn fields_adapter_probe() {
    use exact_core::CoreFault::StaleSlot;
    let bypass = std::env::var_os("FIELDS_STOCK").is_some();
    let discard = std::env::var_os("FIELDS_DISCARD").is_some();
    let text = "> \x60 a\n> \x60";
    let expected = stock::markdown_text(text);
    let got = if bypass {
        stock::markdown_text(text)
    } else {
        crate::carried::markdown_text(text)
    };
    let got = if discard { stock::markdown_text(text) } else { got };
    assert_eq!(got, expected, "result ce_markdown_text");
    let fault = if bypass {
        stock::fault(StaleSlot)
    } else {
        super::fault(StaleSlot)
    };
    let fault = if discard { stock::fault(StaleSlot) } else { fault };
    assert_eq!(fault, stock::fault(StaleSlot), "result ce_fault");
    let mut session = exact_core::CoreSession::new(3);
    session.set_layout_factory(Some(exact_core_layout::driver_all_without_inline));
    let n = session
        .turn(|t| {
            let n = t.create_text("a")?;
            t.set_string_property(n, super::StringProperty::SemanticTag, "textarea")?;
            Ok(n)
        })
        .unwrap();
    let row = session.reader().get(n).unwrap();
    let flags = if bypass {
        stock::editor_flags(&row)
    } else {
        super::editor_flags(&row)
    };
    let flags = if discard { stock::editor_flags(&row) } else { flags };
    assert_eq!(flags, stock::editor_flags(&row), "result ce_editor_flags");
    let make = || [8, 2, 7, 1].map(|key| exact_scene::Removal::new(key, 1));
    let (mut expected, mut got) = (make(), make());
    stock::sort_removals(&mut expected);
    if bypass {
        stock::sort_removals(&mut got);
    } else {
        super::sort_removals(&mut got);
    }
    if discard {
        got = make();
        stock::sort_removals(&mut got);
    }
    assert_eq!(expected.map(|r| r.key), got.map(|r| r.key), "result ce_sort_removals");
}

#[test]
fn fields_navigation_probe() {
    let mut index = super::Keyed::default();
    for (node,key) in [(9,1),(5,2),(1,1),(0,0),(u32::MAX,u64::MAX)] {
        index.put(node, Some((key,node)));
        assert!(index.holds(node));
        assert_eq!(index.nodes.get(&node), Some(&(key,node)));
        assert!(index.by_key.get(&key).unwrap().contains(&node));
    }
    assert!(!index.holds(4));
    assert!(index.backs.insert(4));
    assert!(!index.backs.insert(4));
    assert!(index.holds(4));
    assert!(index.backs.remove(&4));
    assert!(!index.holds(4));
    index.put(9, Some((2,20)));
    assert_eq!(index.by_key.get(&1).unwrap().len(),1);
    assert_eq!(index.by_key.get(&2).unwrap().len(),2);
    index.put(1,None);
    assert!(!index.holds(1));
    assert!(index.by_key.get(&1).is_none());
    assert_eq!(index.nodes[&9],(2,20));
}
