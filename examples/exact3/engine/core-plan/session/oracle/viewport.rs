mod resize_cases;
mod projection {include!("viewport.rs.projection");}
mod viewport_cases {include!("viewport_cases.rs");}

fn viewport_cases() {
    resize_cases::cases();
    use exact_core::layout_seam::{Constraints, LayoutEnv, SessionInputs};
    use exact_core_data::viewport::Sample;
    let bytes = |words:&[u32]| words.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
    for (i,width) in [i32::MIN,-65,-1,0,1,63,64,65,16777217,i32::MAX].into_iter().enumerate() {
        for seed in 0..8 {
            let ios=seed&4!=0;
            let body = [27.999,28.,28.01,f32::NAN][i%4];
            let (inputs,space,viewport,points,pixels)=viewport_cases::sample(seed,width,!width,ios,body);
            let mut rows = vec![width as u32,space.height as u32];
            rows.extend(inputs.insets.map(|v|v as u32));
            rows.extend(inputs.viewport_points.unwrap_or_default().map(f32::to_bits));
            rows.extend(inputs.layout_env.as_ref().map(projection::env_words).unwrap_or([0;34]));
            let expected = [projection::words(&viewport).as_slice(), &points.map(f32::to_bits)].concat();
            let raw = [width,space.height].map(|x|(x as f32/64.).to_bits());
            record_bytes("viewport_boot",87,&bytes(&expected),
                &rows.into_iter().map(u64::from).collect::<Vec<_>>(),
                &[seed.into(),body.to_bits().into(),ios as u64],0,
                &[pixels.into(),u64::from(raw[0]) | u64::from(raw[1])<<32]);
            for mode in 0..5 {
                let mut current=viewport;
                let mut next=viewport;
                if mode==1 { next.points=[303.25,410.]; }
                if mode==2 { next.preferences ^= 0x80000000; }
                if mode==3 { next.fold.hinge_h=f32::NAN; }
                next.ios_accessibility_text_size=None;
                let host=if mode==4 {29.} else {body};
                let old=projection::words(&current);
                let changed=current.resize(next,host);
                if let Some(previous)=changed { assert_eq!(projection::words(&previous),old); }
                let packed=old.into_iter().zip(projection::words(&next))
                    .map(|(a,b)|u64::from(a) | u64::from(b)<<32).collect::<Vec<_>>();
                record_bytes(&format!("viewport_resize_{i}"),88,&bytes(&projection::words(&current)),&packed,
                    &[host.to_bits().into(),if mode<2 {2} else {34}],0,&[changed.is_some() as u64]);
            }
        }
    }

    // Exercise both public resize paths against the pinned viewport resource.
    let plan=contract::compile(include_str!("viewport.contract")).unwrap();
    let space=Constraints::new(640,640);
    let mut inputs=SessionInputs::from(1u64);
    let env=LayoutEnv {viewport:[10.,10.],..Default::default()};
    inputs.layout_env=Some(env);
    inputs.viewport_preferences=71;
    inputs.viewport_points=Some([9.5,9.5]);
    let body=inputs.body;
    let mut session=exact_core_plan::boot_selected(&plan,inputs,space,"/",0.,exact_core_link::dynamic(StyleColumn::Web)).unwrap();
    session.resize_session(&[],space,body).unwrap();
    session.resize_sample(&[],space,body,[10.125,10.]).unwrap();
    let mut next=Sample::from_env(&env);
    next.preferences=73;
    session.resize_env_sample(&[],space,body,next,Some(env),None).unwrap();
    session.resize_env_sample(&[],space,body,next,Some(env),None).unwrap();
}
