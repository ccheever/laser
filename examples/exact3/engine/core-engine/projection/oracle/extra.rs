
#[test]
fn projection_boundaries() {
    let (mut engine, scene) = open_two_images(1234);
    let id = find(&mut engine, "first");
    let active = size_report(&scene,id,"https://door.example/first.png",1.,2.);
    let header = scene.header;
    assert_eq!(engine.image_sizes(&[]), Verdict::Idle);
    for (w,h) in [(0.,0.),(-0.,-0.),(-1.,1.),(1.,-1.),(0.,1.),(1.,0.),(f32::INFINITY,1.),
                  (1.,f32::INFINITY),(1.,f32::NAN),(f32::MIN_POSITIVE,f32::from_bits(1)),(1.,2.)] {
        let _ = engine.image_sizes(&[ImageSize{width:w,height:h,..active.clone()}]);
    }
    for revision in [0,header.revision,header.revision+1,u64::MAX] {
        let _ = engine.image_sizes(&[ImageSize{revision,..active.clone()}]);
        let _ = engine.image_sizes_for_scene(header.session,revision,header.generation,&[active.clone()]);
    }
    let _ = engine.image_sizes_for_scene(0,0,0,&[active.clone()]);
    let _ = engine.image_sizes_for_scene(0,0,0,&[]);
    for source in ["", "x", "https://door.example/first.pnG","🖼"] {
        for w in [0.,1.] {
            let _ = engine.image_sizes(&[ImageSize{source:source.into(),width:w,height:w,..active.clone()}]);
        }
    }
    let _ = engine.image_sizes(&[ImageSize{node:0,..active.clone()}]);
    let other = find(&mut engine,"hide-first");
    let _ = engine.image_sizes(&[size_report(&scene,other,"",0.,0.)]);
    let _ = engine.image_sizes_for_scene(header.session,header.revision,0,
        &[ImageSize{generation: active.generation+1,..active.clone()}]);
    let _ = engine.image_sizes(&[ImageSize{width:2.,..active.clone()},active.clone(),active]);
}
