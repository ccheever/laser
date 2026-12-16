{
    let enabled = ((ctx.images || ctx.vectors) as u32)
        | ((ctx.select_control as u32)<<1)
        | ((ctx.slider as u32)<<2)
        | ((ctx.switch_control as u32)<<3)
        | ((ctx.date_picker as u32)<<4)
        | ((ctx.video as u32)<<5)
        | ((ctx.native_views as u32)<<6)
        | ((ctx.material as u32)<<7)
        | ((ctx.box_shadow as u32)<<8)
        | ((ctx.transform as u32)<<9)
        | ((ctx.scroll_edge as u32)<<10)
        | ((ctx.refresh as u32)<<11)
        | ((ctx.motion as u32)<<12)
        | ((ctx.native_tab_bar as u32)<<13)
        | ((ctx.custom_fonts as u32)<<14)
        | ((ctx.keyboard_host as u32)<<15)
        | ((ctx.image_load as u32)<<16);
    let mut dst=[0;1024];
    let n=k::at_link_verify(enabled,symbols.as_bytes(),&mut dst).unwrap();
    if n!=0 { return Err(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned().into()); }
}
