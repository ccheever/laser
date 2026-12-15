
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

fn ea_default_sample(empty:bool) -> ViewportSample {
    let mut w=[0u32;55];
    assert!(ea_k::ea_view_default(empty,&mut w).unwrap());
    ea_unpack(w)
}

fn ea_project(op:u32,w:[u32;55])->ViewportSample {
    let mut dst=[0;55];
    assert!(ea_k::ea_view_project(op,&w,&mut dst).unwrap());
    ea_unpack(dst)
}

fn ea_unpack(w:[u32;55])->ViewportSample {
    let f=|i:usize| f32::from_bits(w[i]);
    let edge=|i:usize| [f(i),f(i+1),f(i+2),f(i+3)];
    let [top,right,bottom,left]=edge(10);
    ViewportSample{
        width:f(7), height:f(8), font:f(9),
        safe_area:SafeAreaInsets{top,right,bottom,left}, keyboard_height:f(14),
        regions:LayoutRegions{present:w[4]!=0,edges:std::array::from_fn(|i|edge(15+4*i))},
        fold:ViewportFold{posture:w[0].try_into().unwrap(),cols:w[1].try_into().unwrap(),rows:w[2].try_into().unwrap(),
            segment_count:w[3].try_into().unwrap(),separating:w[5]!=0,hinge_x:f(35),hinge_w:f(36),
            hinge_y:f(37),hinge_h:f(38),segments:std::array::from_fn(|i|{
                let [x,y,width,height]=edge(39+4*i);
                SegmentRect{x,y,width,height}
            })}, preferences:w[6]
    }
}
