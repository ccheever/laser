fn write_sound(w:&wav::Sound,packed:bool)->Vec<u8>{
    let src=w.samples.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
    let mut dst=vec![0;16+src.len()];
    assert_eq!(ab_bridge::ga_write_sound(w.rate,w.channels.into(),packed.into(),&src,&mut dst).unwrap(),0);
    dst
}

fn write_picture(laid:&layout::Laid)->Vec<u8>{
    let rects=laid.rects.iter().flat_map(|r|[r.name as u32,(r.name>>32)as u32,r.x,r.y,r.w,r.h,r.pivot[0]as u32,r.pivot[1]as u32]).collect::<Vec<_>>();
    let [a,rows]=laid.grid.unwrap_or([laid.rects.len()as u32,0]);
    let write=|dst:&mut[u8]|ab_bridge::ga_write_picture(laid.size[0],laid.size[1],laid.sampling as u32,laid.border,
        u32::from(laid.grid.is_none()),a,rows,&rects,&laid.pixels,dst).unwrap() as usize;
    let mut dst=vec![0;write(&mut [])];
    assert_eq!(write(&mut dst),dst.len());
    dst
}
