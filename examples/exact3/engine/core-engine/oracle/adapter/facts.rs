fn facts(
    core: &Reader<'_>,
    row: &TextNode,
    site: Site,
    button: bool,
) -> (u32, u32, u32, u32, i32, u32, String, String, String) {
    let layout = row.layout;
    let parent = layout
        .and_then(|l| l.parent)
        .and_then(|id| core.reader().get(id))
        .and_then(|r| r.layout);
    let paint = core.paint(site.declaration, row, [0.0; 2]);
    let p = paint.as_ref();
    let z = p.and_then(|p| p.z_index);
    let opacity = p.and_then(|p| p.opacity);
    let c = row.properties.carried();
    let material = match c
        .as_ref()
        .and_then(|c| c.get(exact_schema::PropId::BackgroundMaterial as u16))
    {
        Some(exact_core::scene_delta::columns::Value::Str(s)) => s.with_str(str::to_owned),
        _ => String::new(),
    };
    let mode = layout.is_some_and(|l| l.relative) as u32
        | ((layout.is_some_and(|l| l.sticky()) as u32) << 1)
        | ((z.is_some() as u32) << 2)
        | ((opacity.is_some() as u32) << 3)
        | ((p.and_then(|p| p.translate).is_some() as u32) << 4)
        | ((p.and_then(|p| p.scale).is_some() as u32) << 5)
        | ((p.and_then(|p| p.tint).is_some() as u32) << 6)
        | ((button as u32) << 7)
        | ((c
            .as_ref()
            .and_then(|c| c.get(exact_schema::PropId::Popover as u16))
            .is_some() as u32)
            << 8);
    let text = |field| {
        row.properties
            .string(field)
            .map(|s| s.try_string().unwrap())
            .unwrap_or_default()
    };
    (
        site.node_type.into(),
        mode,
        layout.map_or(0, |l| l.display as u32),
        parent.map_or(0, |p| p.display as u32),
        z.unwrap_or(0),
        opacity.unwrap_or(0.0).to_bits(),
        text(StringProperty::ImageSource),
        text(StringProperty::SemanticTag),
        material,
    )
}
