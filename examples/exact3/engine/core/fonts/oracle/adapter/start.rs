    let (id, cap) = named.font;
    let t = &style.text;
    let mut fields = [
        style.font_size as u32, t.precise_size, style.inherits.into(),
        t.presence.into(), t.weight.into(), t.start.weight.into(),
        t.start.weight_said.into(), t.start.leading, t.start.leading_kind as u32,
    ];
    let status = core_k::core_named_start(
        named.column.into(), id.into(), cap.to_bits(), named.body.points().to_bits(),
        named.shorthand, named.own_leading, &mut fields,
    ).unwrap();
    match status {
        0 => (),
        15 => return Err(MalformedStyle),
        34 => return Err(CoreFault::LayoutRefused(crate::layout_seam::LayoutRefusalKey::FontRange)),
        _ => return Err(CoreFault::InvalidPlan),
    }
    style.font_size = fields[0] as i32;
    style.inherits = fields[2] as u16;
    let t = &mut style.text;
    t.precise_size = fields[1];
    t.presence = fields[3] as u8;
    t.weight = fields[4] as u16;
    t.start.weight = fields[5] as u16;
    t.start.weight_said = fields[6] != 0;
    t.start.leading = fields[7];
    t.start.leading_kind = k_kind(fields[8]);
    Ok(())
