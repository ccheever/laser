{
    let enabled=k::at_link_groups(&[
        ctx.images as u8,
        ctx.vectors as u8,
        ctx.select_control as u8,
        ctx.slider as u8,
        ctx.switch_control as u8,
        ctx.date_picker as u8,
        ctx.video as u8,
        ctx.native_views as u8,
        ctx.material as u8,
        ctx.box_shadow as u8,
        ctx.transform as u8,
        ctx.scroll_edge as u8,
        ctx.refresh as u8,
        ctx.motion as u8,
        ctx.native_tab_bar as u8,
        ctx.custom_fonts as u8,
        ctx.keyboard_host as u8,
        ctx.image_load as u8,
    ]).unwrap();
    let mut dst=[0;1024];
    let n=k::at_link_verify(enabled,symbols.as_bytes(),&mut dst).unwrap();
    if n!=0 { return Err(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned().into()); }
}
