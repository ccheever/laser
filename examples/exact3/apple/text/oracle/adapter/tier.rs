#[cfg(feature = "tier2-stress-lab")]
fn append_visible_record(wire: &mut Vec<u8>, index: u32, y: f32, height: f32, lines: &[Line]) {
    let mut rows=Vec::new();
    let mut glyphs=Vec::new();
    for line in lines {
        rows.extend([line.origin.raw() as u32,line.block.raw() as u32,line.baseline.raw() as u32,
            line.used.raw() as u32,line.height.raw() as u32,line.glyphs.len() as u32]);
        for g in &line.glyphs {
            glyphs.extend([g.font.0,g.glyph.id,g.inline.raw() as u32,g.baseline.raw() as u32,
                g.glyph.x_offset.to_bits(),g.glyph.y_offset.to_bits()]);
        }
    }
    let start=wire.len();
    // Each glyph may start its own face run.
    wire.resize(start+32+24*lines.len()+22*(glyphs.len()/6),0);
    let n=crate::tier_k::apple_text_record(index,y.to_bits(),height.to_bits(),
        &rows,&glyphs,&mut wire[start..]).unwrap();
    assert!(n>0);
    wire.truncate(start+n as usize);
}

#[cfg(feature = "tier2-stress-lab")]
fn stress_samples()->Vec<(Items,Direction)> {
    (0..12).map(|i|{
        let mut buf=[0u8;512];
        let n=crate::tier_k::apple_session_stress_prepare(i,&mut buf).unwrap();
        assert_ne!(n,0);
        let d=if n>>31==0 {Direction::Ltr} else {Direction::Rtl};
        (Items::plain(core::str::from_utf8(&buf[..(n&0x7fffffff) as usize]).unwrap()),d)
    }).collect()
}
