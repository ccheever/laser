type StackFacts<'a> = (u32, u32, u32, u32, i32, u32, &'a str, &'a str, &'a str);

fn loan_text<R>(text: Option<&exact_core::scene_delta::Text>, f: impl FnOnce(&str) -> R) -> R {
    match text {
        Some(held) => held.with_str(f),
        None => f(""),
    }
}

fn with_facts<R>(
    core: &Reader<'_>,
    row: &TextNode,
    site: Site,
    button: bool,
    next: impl Fn(u32, Option<&str>) -> u32,
    result: impl FnOnce(StackFacts<'_>) -> R,
) -> R {
    let layout = row.layout;
    let parent = layout
        .and_then(|l| l.parent)
        .and_then(|id| core.reader().get(id))
        .and_then(|r| r.layout);
    let paint = core.paint(site.declaration, row, [0.0; 2]);
    let p = paint.as_ref();
    let z = p.and_then(|p| p.z_index);
    let opacity = p.and_then(|p| p.opacity);
    let image = row.properties.string(StringProperty::ImageSource);
    let c = row.properties.carried();
    let material = match c
        .as_ref()
        .and_then(|c| c.get(exact_schema::PropId::BackgroundMaterial as u16))
    {
        Some(exact_core::scene_delta::columns::Value::Str(s)) => Some(s),
        _ => None,
    };
    let mode = layout.is_some_and(|l| l.relative) as u32
        | ((layout.is_some_and(|l| l.sticky()) as u32) << 1)
        | ((z.is_some() as u32) << 2)
        | ((opacity.is_some() as u32) << 3)
        | ((p.and_then(|p| p.translate).is_some() as u32) << 4)
        | ((p.and_then(|p| p.scale).is_some() as u32) << 5)
        | ((p.and_then(|p| p.tint).is_some() as u32) << 6)
        | ((button as u32) << 7);
    let kind = site.node_type.into();
    let semantic = match next(kind, None) {
        0 => None,
        1 => row.properties.string(StringProperty::SemanticTag),
        other => panic!("invalid semantic request {other}"),
    };
    loan_text(semantic.as_ref(), |tag| {
        let popover = match next(kind, Some(tag)) {
            0 => false,
            2 => c.as_ref().and_then(|columns|
                columns.get(exact_schema::PropId::Popover as u16)).is_some(),
            other => panic!("invalid popover request {other}"),
        };
        loan_text(image.as_ref(), |image| loan_text(material, |material| {
            result((
                kind,
                mode | ((popover as u32) << 8),
                layout.map_or(0, |l| l.display as u32),
                parent.map_or(0, |p| p.display as u32),
                z.unwrap_or(0),
                opacity.unwrap_or(0.0).to_bits(),
                image, tag, material,
            ))
        }))
    })
}

fn stack_input(core: &Reader<'_>, row: &TextNode, site: Site, button: bool) -> u64 {
    with_facts(core, row, site, button,
        |kind, tag| k::ce_stack_extra(kind, tag.is_some(), tag.unwrap_or("").as_bytes()).unwrap(),
        |(kind, mode, display, parent, z, opacity, image, semantic, material)| {
            k::ce_stack_read(
                kind, mode, display, parent, z, opacity,
                image.as_bytes(), semantic.as_bytes(), material.as_bytes(),
            ).unwrap()
        })
}
