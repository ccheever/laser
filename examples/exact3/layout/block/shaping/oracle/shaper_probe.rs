#[test]
fn shaping_routes_shaper(){
    for skip in [false,true]{
        for route in ["dispatch","directory","same","text","glyphs"]{
            let mut b=BatchShaper::default();
            let mut input=ShapeInput{paragraph:"Test".into(),target:0..4,context:0..4,font:FontId(1),features:Default::default(),
              level:BidiLevel(1),script:Script(0),lang:Lang(0),metric_revision:0};
            crate::SHAPE_SKIP.with(|s|s.set(if skip{route}else{""}));
            let n=match route{
                "dispatch"=>b.configure(&[TextStyle::default()],0,EnvRevision(19),Epoch(2)),
                "text"=>b.poll_text(&input.paragraph).is_ready() as usize,
                "glyphs"=>{
                    b.ready.insert(input.clone(),Some(Err(ShapeFailure::Unavailable)));
                    b.shape(&input.request()).glyphs.len()
                }
                _=>{
                    b.collect(&input.request());
                    input.paragraph="Test".into();
                    b.collect(&input.request());
                    b.pending.len()
                }
            };
            crate::SHAPE_SKIP.with(|s|s.set(""));
            eprintln!("\nshaping-bypass {route} {skip} {n}");
        }
    }
}
