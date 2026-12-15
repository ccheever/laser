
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
    if code==0 {return Ok(())}
    // Rust's interface requires a static borrow. Intern the bytes returned by K.
    static MESSAGES:[std::sync::OnceLock<String>;11]=[const {std::sync::OnceLock::new()};11];
    let mut buf=[0;128];
    let n=usize::try_from(ea_k::ea_view_message(code,&mut buf).unwrap()).unwrap();
    let msg=std::str::from_utf8(&buf[..n]).unwrap();
    let stored=MESSAGES[usize::try_from(code-1).unwrap()].get_or_init(||msg.to_owned());
    assert_eq!(stored,msg);
    Err(stored.as_str())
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
