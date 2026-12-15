pub(super) fn field(
    sides: &mut Sides,
    node: u32,
    kind: Kind,
    site: Site,
    control: Option<&str>,
    source: &exact_core::scene_delta::TextNode,
    linked: Option<NativeTables>,
) -> Result<(), String> {
    let mut p = packet::Packet::new(Default::default());
    let props = &source.properties;
    let mut a = [0; 20];
    a[0] = node;
    a[1] = kind as u32;
    a[2] = control.map_or(0, |s| p.text(s));
    a[3] = p.word(props, StringProperty::SemanticTag);
    a[4] = site.content_sizing as u32;
    a[5] = site.placeholder_colour.is_some() as u32;
    [a[6], a[7]] = site.placeholder_colour.unwrap_or_default();
    a[8] = p.word(props, StringProperty::Placeholder);
    a[9] = linked.and_then(|l| l.field).is_some() as u32;
    for (i, key) in [
        PropId::Markup,
        PropId::Autocapitalize,
        PropId::InputMode,
        PropId::EnterKeyHint,
        PropId::Autocomplete,
        PropId::Autocorrect,
        PropId::Spellcheck,
    ]
    .into_iter()
    .enumerate()
    {
        a[10 + i] = p.column(props, key);
    }
    a[18] = (props.flag(PropId::Multiple as u16) == Some(true)) as u32;
    for (i, key) in [
        PropId::SmartQuotes,
        PropId::SmartDashes,
        PropId::TextReplacement,
    ]
    .into_iter()
    .enumerate()
    {
        a[19] |= ((props.flag(key as u16) == Some(false)) as u32) << i;
    }
    p.check()?;
    let mut b = [0; 16];
    let status =
        ce_native_abi::ce_native_field(&a, &p.pool, &mut b).map_err(|e| format!("{e:?}"))?;
    field_result(status, &p, &a, &b)?;
    if b[0] != 0 {
        let row = FieldHints {
            node: b[0],
            capitalization: b[1],
            keyboard: b[2],
            returnkey: b[3],
            content: b[4],
            correction_off: b[5],
            spelling_off: b[6],
            multiple: b[7],
            markdown: b[8],
            content_sizing: b[9],
            substitutions_off: b[10],
            secure: b[11],
            coloured: b[12],
            light: b[13],
            dark: b[14],
            ..Default::default()
        };
        insert(sides, row, p.read(b[15]).into());
    }
    Ok(())
}

fn field_result(status: u32, p: &packet::Packet, a: &[u32], b: &[u32]) -> Result<(), String> {
    let bad = |name: &str, s: &str| {
        format!(
            "{name} `{}` has no UIKit meaning; use a token in scene/tables/scene.json",
            s.to_ascii_lowercase()
        )
    };
    match status {
        0=>(),
        3=>return Err(bad("capitalization",p.read(a[11]))),
        4=>return Err(bad("keyboard",p.read(a[12]))),
        5=>return Err(bad("returnkey",p.read(a[13]))),
        6=>return Err(format!("autocomplete `{}` has invalid HTML autofill tokens; use one field token after its section and address/contact qualifiers",p.read(a[14]))),
        7=>return Err(bad("content",&p.read(a[14])[b[1] as usize..b[2] as usize])),
        s=>return Err(format!("field projection refused {s}"))
    }
    Ok(())
}
