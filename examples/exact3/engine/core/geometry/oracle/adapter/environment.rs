fn k_fold(f:&ViewportFold)->[u32;25]{
    let mut dst=[0;25];
    dst[..5].copy_from_slice(&[f.posture as u32,f.cols as u32,f.rows as u32,f.separating as u32,f.segment_count as u32]);
    dst[5..9].copy_from_slice(&[f.hinge_x,f.hinge_y,f.hinge_w,f.hinge_h].map(f32::to_bits));
    for (r,chunk) in f.segments.iter().zip(dst[9..].chunks_exact_mut(4)){
        chunk.copy_from_slice(&[r.x,r.y,r.width,r.height].map(f32::to_bits));
    }
    dst
}
fn k_regions(r:&LayoutRegions)->[u32;20]{
    let mut words=[0;20];
    for (i,v) in r.edges.iter().flatten().enumerate(){words[i]=v.to_bits();}
    words
}
fn k_validate(code:u32)->Result<(),&'static str>{
    if code==0{return Ok(())}
    Err([
"viewport fold posture must be 0 (continuous) or 1 (folded)",
"viewport fold cols and rows must each be at least 1",
"viewport fold grid exceeds maximum 4 segments",
"1x1 viewport fold must carry 0 segments",
"viewport fold segment_count must equal cols * rows",
"viewport fold hinge coordinates must be finite and non-negative",
"viewport fold segment rect must have finite non-negative dimensions",
"layout region inset must be finite",
"safe_area inset must be finite and non-negative",
"viewport dimension must be finite and non-negative",
"keyboard_gap must be finite and non-negative",
"keyboard_height must be finite and non-negative",
    ][code as usize-1])
}
