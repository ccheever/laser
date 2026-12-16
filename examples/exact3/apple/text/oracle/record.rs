fn edge(i:u32,seed:u32)->u32 {
    [0,0x80000000,0x7f800000,0xff800000,0x7fc01234,0xff9af638,1,0x80000001,
     seed,seed,seed,seed,seed,seed,seed,seed][i as usize%16]
}
fn main() {
    let count=std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let mut seed=0x711a_u32;
    let mut n=0;
    for i in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let y=edge(i,seed);
        let height=edge(i/16,seed.rotate_left(19));
        let x=edge(i/9,seed.rotate_left(11));
        let dy=edge(i/7,seed.rotate_left(5));
        // The increment is finite. Rust quiets a signalling input and
        // retains its low payload bits on this native target.
        let block=seed as i32;
        let raw=seed.rotate_left(17) as i32;
        let h=block.saturating_add(raw) as f32/64.;
        let mut progress=[y,i,0,0,0];
        assert!(k::apple_text_place(&mut progress,block,raw,seed).unwrap());
        let mut cursor_y=f32::from_bits(y);
        cursor_y+=h+STRESS_PARAGRAPH_GAP;
        let actual=f32::from_bits(progress[0]);
        if cursor_y.is_nan() {
            assert!(actual.is_nan());
            assert_eq!(progress[0],y|0x00400000,"cursor payload i={i} y={y:x}");
        } else {assert_eq!(progress[0],cursor_y.to_bits(),"i={i} y={y:x}");}
        assert_eq!(&progress[1..],&[i.saturating_add(seed),0,y,h.to_bits()]);
        let row=[1,seed,4,seed>>1,64,1];
        let glyphs=[seed%5,seed%100000,seed,seed/2,x,dy];
        let line=Line{origin:Unit(1),block:Unit(seed as i32),baseline:Unit(4),used:Unit((seed>>1) as i32),
            height:Unit(64),glyphs:vec![Placed{font:(glyphs[0],),glyph:Glyph{id:glyphs[1],
            x_offset:f32::from_bits(x),y_offset:f32::from_bits(dy)},inline:Unit(seed as i32),baseline:Unit((seed/2) as i32)}]};
        let mut expected=vec![];
        append_visible_record(&mut expected,i,f32::from_bits(y),f32::from_bits(height),&[line]);
        let mut dst=[0x55;80];
        let len=k::apple_text_record(i,y,height,&row,&glyphs,&mut dst).unwrap();
        assert_eq!(len,expected.len() as i64);
        assert_eq!(&dst[..len as usize],expected,"index={i}, y={y:x}, height={height:x}, glyphs={glyphs:x?}");
        assert_eq!(dst[len as usize],0x55);
        let width=edge(i+1,seed);
        assert_eq!(k::apple_text_reflow_width(width).unwrap(),f32::from_bits(width).clamp(80.,2000.).to_bits(),"width={width:x}");
        let (top,h,scroll_y,viewport_h)=(f32::from_bits(y),f32::from_bits(height),f32::from_bits(x),f32::from_bits(dy));
        let low=(scroll_y-100.).max(0.);
        let high=scroll_y+viewport_h.max(200.)+100.;
        assert_eq!(k::apple_text_intersects(y,height,x,dy).unwrap(),top+h>=low && top<=high,"i={i} y={y:x} h={height:x} scroll={x:x} viewport={dy:x}");
        n+=1;
    }
    println!("{n}");
}
