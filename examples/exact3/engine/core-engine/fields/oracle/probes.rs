// Extra test in the scratch library. The original helper bodies in
// stock are taken from the pinned tree by probes.py.
#[test]
fn fields_adapter_probe() {
    use exact_core::CoreFault::StaleSlot;
    let bypass = std::env::var_os("FIELDS_STOCK").is_some();
    let text = "> \x60 a\n> \x60";
    let expected = stock::markdown_text(text);
    let got = if bypass {
        stock::markdown_text(text)
    } else {
        crate::carried::markdown_text(text)
    };
    assert_eq!(got, expected);
    let fault = if bypass {
        stock::fault(StaleSlot)
    } else {
        super::fault(StaleSlot)
    };
    assert_eq!(fault, stock::fault(StaleSlot));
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
    assert_eq!(flags, stock::editor_flags(&row));
    let make = || [8, 2, 7, 1].map(|key| exact_scene::Removal::new(key, 1));
    let (mut expected, mut got) = (make(), make());
    stock::sort_removals(&mut expected);
    if bypass {
        stock::sort_removals(&mut got);
    } else {
        super::sort_removals(&mut got);
    }
    assert_eq!(expected.map(|r| r.key), got.map(|r| r.key));
}
