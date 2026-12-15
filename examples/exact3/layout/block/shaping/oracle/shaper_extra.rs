#[test]
fn multi_poll(){
    let mut b=BatchShaper::default();
    let mut styles=vec![TextStyle::default();33];
    styles[32].font.size=18.;
    let at=b.configure(&styles,0,EnvRevision(173),Epoch(5));
    assert_eq!(b.configure(&styles,at,EnvRevision(11),Epoch(7)),33);
    let _=b.metrics(FontId(1));let _=b.metrics(FontId(0));
    let key=NodeKey{index:1,generation:1};
    let io=Rc::new(PreparationReply::new(key,FragmentArena::default()));
    b.preparation=Some(io.clone());
    let text:ShapeParagraph="a".repeat(65537).into();
    let other:ShapeParagraph="a".repeat(65537).into();
    let _=b.poll_text(&text);
    assert!(b.poll_text(&other).is_pending());
    assert!(b.poll_text(&other).is_ready());
    let _=b.poll_text(&"hi".into());
    let mut input=ShapeInput{paragraph:text,target:0..4097,context:0..65537,font:FontId(1),features:Default::default(),
        level:BidiLevel(0),script:Script(0),lang:Lang(0),metric_revision:0};
    for i in 0..34{
        input.font=FontId(i);b.collect(&input.request());b.collect(&input.request());
    }
    assert!(b.poll_batch().is_pending());
    assert!(io.take_post().is_some());assert!(io.take_post().is_none());
    let mut runs=vec![Err(ShapeFailure::Unavailable);34];
    let mut run=DeterministicShaper::default().shape(&input.request());
    run.unsafe_to_break=None;
    runs[33]=Ok(Rc::new(run));
    assert!(!io.receive(&runs));assert!(io.receive(&runs));
    assert!(b.poll_batch().is_pending());assert!(b.poll_batch().is_ready());
    for _ in 0..3{let _=b.poll_shape(&input.request());}
    input.font=FontId(23);
    for _ in 0..5{let _=b.poll_shape(&input.request());}
    input.target=0..4096;
    b.preparation=None;
    let _=b.poll_shape(&input.request());
    b.deliver(&[Err(ShapeFailure::Unavailable)]);
    let _=b.poll_shape(&input.request());
}
