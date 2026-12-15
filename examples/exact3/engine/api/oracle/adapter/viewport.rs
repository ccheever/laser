
fn ea_words(s:ViewportSample)->[u32;55] {
    let f=s.fold;
    let mut w=[0;55];
    w[..7].copy_from_slice(&[f.posture as u32,f.cols as u32,f.rows as u32,f.segment_count as u32,
        s.regions.present as u32,f.separating as u32,s.preferences]);
    let v=[s.width,s.height,s.font,s.safe_area.top,s.safe_area.right,s.safe_area.bottom,s.safe_area.left,
        s.keyboard_height].into_iter().chain(s.regions.edges.into_iter().flatten())
        .chain([f.hinge_x,f.hinge_w,f.hinge_y,f.hinge_h])
        .chain(f.segments.into_iter().flat_map(|r|[r.x,r.y,r.width,r.height]));
    for (slot,x) in w[7..].iter_mut().zip(v){*slot=x.to_bits()}
    w
}

fn ea_error(code:u32)->Result<(),&'static str> {
    let messages=[
        "",
        "viewport width, height, and font must be finite and positive",
        "safe area insets must be finite and non-negative",
        "keyboard_height must be finite and non-negative",
        "layout region inset must be finite",
        "viewport fold posture must be 0 (continuous) or 1 (folded)",
        "viewport fold cols and rows must each be at least 1",
        "viewport fold grid exceeds maximum 4 segments",
        "1x1 viewport fold must carry 0 segments",
        "viewport fold segment_count must equal cols * rows",
        "viewport fold hinge coordinates must be finite and non-negative",
        "viewport fold segment rect must have finite non-negative dimensions",
    ];
    if code==0 {Ok(())} else {Err(messages[code as usize])}
}
