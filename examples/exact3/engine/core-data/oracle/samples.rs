use exact_core_data::{host_facts as host, terminal_surface as term, viewport as vp};
use exact_plan::{builder::PlanBuilder, Plan, TypeKind};

fn shape(fields: &[(&str, TypeKind)]) -> (Plan, TypesId, String) {
    let mut b = PlanBuilder::new(0, 0);
    let mut wire = (u32::try_from(fields.len()).unwrap()).to_le_bytes().to_vec();
    let mut types = vec![];
    for &(name, kind) in fields {
        wire.push(kind as u8);
        wire.extend((u32::try_from(name.len()).unwrap()).to_le_bytes());
        wire.extend(name.as_bytes());
        wire.extend(0u32.to_le_bytes());
        types.push((name, b.primitive(kind)));
    }
    let ty = b.record("Sample", &types);
    (b.plan().clone(), ty, kbytes(&wire))
}

fn answer(name: &str, init: &str, call: &str, value: Option<Value>) {
    println!("pub fn test_cd_{name}() -> bool:\n\tvar dst: FixedArray[u8, 512]=fixed_new()\n{init}\tlet n={call}");
    if let Some(v) = value {
        let bytes = v.to_bytes();
        println!(
            "\treturn n=={} and dst.as_slice().eq_at(0, {})",
            bytes.len(),
            kbytes(&bytes)
        );
    } else {
        println!("\treturn n==0");
    }
}

fn samples() {
    use TypeKind::{Bool, Number, String as Text};
    for (i, name) in ["mode", "unknown"].into_iter().enumerate() {
        let (p, t, s) = shape(&[
            (name, Text),
            ("log", Number),
            ("images", Text),
            ("colors", Number),
            ("printed", Text),
            ("seq", Number),
        ]);
        let mut a = term::Sample::default();
        answer(
            &format!("default_{i}"),
            "",
            &format!("cd_terminal_default(schema: {s}, edit dst: dst.as_mut_slice())"),
            term::project(&p, t, &a),
        );
        a.seq = u64::MAX;
        a.log = 9_007_199_254_740_993;
        a.printed = "🐾".into();
        answer(&format!("term_{i}"),"",&format!("cd_terminal_project(schema: {s}, mode: b\"fullscreen\", images: b\"blocks\", printed: {}, colors: 24, log: {}, seq: {}, edit dst: dst.as_mut_slice())",kbytes(a.printed.as_bytes()),a.log,a.seq),term::project(&p,t,&a));
    }
    let (p, t, s) = shape(&[
        ("width", Number),
        ("height", Number),
        ("accessibilityTextSize", Bool),
        ("prefersContrast", Text),
        ("prefersColorScheme", Text),
        ("prefersReducedTransparency", Bool),
        ("prefersReducedMotion", Bool),
        ("horizontalViewportSegments", Number),
        ("devicePosture", Text),
        ("displayMode", Text),
    ]);
    for (i, (prefs, size)) in [(0, 27.9f32), (4, 28.), (10, 30.), (31, 0.)]
        .into_iter()
        .enumerate()
    {
        let mut a = vp::Sample::from_points([320., 480.]).with_host_body(true, size);
        a.preferences = prefs;
        let init=format!("\tvar v: FixedArray[u32, 34]=fixed_new()\n\tvar meta: FixedArray[u32, 2]=fixed_new()\n\tif not cd_viewport_from_points(width: {}, height: {}, edit dst: v.as_mut_slice()): return false\n\tv[7]={prefs}\n\tv[11]=cd_viewport_with_host_body(ios: true, points: {})\n",320f32.to_bits(),480f32.to_bits(),size.to_bits());
        answer(&format!("view_sample_{i}"),&init,&format!("cd_viewport_project(v: v.as_slice(), meta: meta.as_slice(), schema: {s}, shape: b\"\", ios: false, edit dst: dst.as_mut_slice())"),vp::project(&p,t,&a));
    }
    for (i, source) in [
        "exactPage",
        "exactTime",
        "exactViewport",
        "exactActivities",
        "exactDelivery",
        "exactSurface",
        "exactAccount",
        "exactSurfaceX",
    ]
    .into_iter()
    .enumerate()
    {
        println!("pub fn test_cd_host_{i}() -> bool:\n\treturn cd_host_is_host_resource(b\"{source}\")=={}",host::is_host_resource(source));
    }
}

fn folds(){
    use exact_core::layout_seam::SegmentRect;
    let (_,_,shape)=shape(&[("height",TypeKind::Number),("x",TypeKind::Number)]);
    for (i,max) in [1u32,2,3].into_iter().enumerate() {
        let mut b=PlanBuilder::new(0,0);
        let n=b.primitive(TypeKind::Number);
        let item=b.record("Rect",&[("height",n),("x",n)]);
        let list=b.list_with_maximum(item,std::num::NonZeroU32::new(max));
        let ty=b.record("Fold",&[("segments",list)]);
        let mut sample=vp::Sample::from_points([420.,640.]);
        sample.fold.segment_count=2;
        sample.fold.cols=2;
        sample.fold.segments[0]=SegmentRect::new(0.,0.,210.,640.);
        sample.fold.segments[1]=SegmentRect::new(210.,0.,210.,640.);
        let mut wire=1u32.to_le_bytes().to_vec();
        wire.push(TypeKind::List as u8);
        wire.extend(8u32.to_le_bytes());
        wire.extend(b"segments");
        wire.extend(0u32.to_le_bytes());
        let init=format!("\tvar v: FixedArray[u32, 34]=fixed_new()\n\tvar meta: FixedArray[u32, 4]=fixed_new()\n\tmeta[0]={max}\n\tmeta[1]=6\n\tmeta[3]=29\n\tv[9]=2\n\tv[12]=2\n\tv[16]={}\n\tv[17]={}\n\tv[20]={}\n",640f32.to_bits(),210f32.to_bits(),640f32.to_bits());
        answer(&format!("fold_{i}"),&init,&format!("cd_viewport_project(v: v.as_slice(), meta: meta.as_slice(), schema: {}, shape: {shape}, ios: false, edit dst: dst.as_mut_slice())",kbytes(&wire)),vp::project(b.plan(),ty,&sample));
    }
    for (i,width) in [320f32,321.].into_iter().enumerate(){
        let mut a=vp::Sample::from_points([320.,480.]);
        let b=vp::Sample::from_points([width,480.]);
        let change=a.resize(b,30.).is_some();
        println!("pub fn test_cd_resize_{i}() -> bool:\n\tvar a: FixedArray[u32, 34]=fixed_new()\n\tvar b: FixedArray[u32, 34]=fixed_new()\n\tvar old: FixedArray[u32, 34]=fixed_new()\n\tif not cd_viewport_from_points(width: {}, height: {}, edit dst: a.as_mut_slice()): return false\n\tif not cd_viewport_from_points(width: {}, height: {}, edit dst: b.as_mut_slice()): return false\n\tif cd_viewport_resize(edit current: a.as_mut_slice(), next: b.as_slice(), host: {}, edit old: old.as_mut_slice())!={change}: return false\n\treturn a[0]=={}",320f32.to_bits(),480f32.to_bits(),width.to_bits(),480f32.to_bits(),30f32.to_bits(),a.points[0].to_bits());
    }
}
