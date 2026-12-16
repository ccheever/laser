// The same generated bits occupy every floating input in turn. NaN is a
// class, all other values (including either sign of zero) must match by bits.
fn aw_numeric_cases() -> usize {
    use crate::k::*;
    fn same(x:f32,y:f32) { if x.is_nan() {assert!(y.is_nan())} else {assert_eq!(x.to_bits(),y.to_bits())} }
    fn wide(x:f64,y:f64) { if x.is_nan() {assert!(y.is_nan())} else {assert_eq!(x.to_bits(),y.to_bits())} }
    let mut state=0x151cf8f529cb87u64;
    let mut reference=world(Seed::None);
    let mut count=0;
    let mut touch=AwTouch{focused:true,..Default::default()};
    for i in 0..4096 {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x=[-0.,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-f32::from_bits(1),f32::MAX]
            .get(i).copied().unwrap_or(f32::from_bits(state as u32));
        let y=[-0.,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-f64::from_bits(1),f64::MAX]
            .get(i).copied().unwrap_or(f64::from_bits(state));
        let pixels=[(state>>32) as u32%8195,(state as u32)%8195];
        let mut resize=AwResize{width:1,height:2,scale:x,stage:0};
        assert_eq!(aw_resize_request(&mut resize,false,false,false).unwrap(),2);
        same(x,resize.scale);
        let mut history=AwHistory::default();
        let mut saved=[AwAnchorRow::default();1];
        let mut last=None;
        for [sx,sy,depth] in [[x,1.,1.],[1.,x,1.],[1.,1.,x]] {
            let next=WorldAnchor{id:0,screen_x:sx,screen_y:sy,depth,visible:true};
            let row=AwAnchorRow{id:0,screen:AwScreen{x:sx,y:sy},depth,visible:1};
            for _ in 0..2 {
                let changed=last!=Some(next);
                assert_eq!(aw_history(&mut history,&mut saved,&[row]).unwrap(),u32::from(changed));
                if changed {last=Some(next);}
                let prior=last.unwrap();
                same(prior.screen_x,saved[0].screen.x);
                same(prior.screen_y,saved[0].screen.y);
                same(prior.depth,saved[0].depth);
            }
        }
        let expected=crate::view_facts_with_safe(pixels,x,[x;4]);
        let v=aw_view(pixels[0],pixels[1],x,x,x,x,x).unwrap();
        let mut view=AwView{width:pixels[0],height:pixels[1],scale:x,..Default::default()};
        let insets=aw_insets(&mut view,x,x,x,x).unwrap();
        let resized=aw_resize(&mut view,pixels[0],pixels[1],x).unwrap();
        for got in [v,insets,resized] {
            same(expected.points[0],got.x); same(expected.points[1],got.y);
            same(expected.scale,got.scale);
            for (a,b) in expected.safe.into_iter().zip([got.top,got.right,got.bottom,got.left]) {same(a,b)}
        }
        let p=aw_layer(&v).unwrap();
        assert_eq!(expected.pixels().unwrap_or([0,0]),[p.width,p.height],"pixels {i}");
        same(crate::sanitize_safe_area([x;4])[0],aw_safe(x).unwrap());
        same(if x.is_finite(){x.clamp(0.,1.)}else{0.5},aw_level(x).unwrap());
        assert_eq!(aw_axis(5,x).unwrap(),x.is_finite());
        let vp=aw_viewport(x,x).unwrap();
        wide(x as f64,vp.x); wide(x as f64,vp.y);
        let a=aw_fixture_anchor(y,y,0).unwrap();
        let sample=fixture::reference_anchor([y,y]);
        same(sample.screen_x,a.screen_x); same(sample.screen_y,a.screen_y);
        reference.view_points=[y,y];
        let ptr=reference.pointer(PointerPhase::Down,[y,y]);
        assert_eq!(ptr.position,[aw_position(y).unwrap() as i32;2]);
        assert_eq!(ptr.view_size,[aw_extent(y).unwrap();2]);
        for [x1,y1,t] in [[y,1.,1.],[1.,y,1.],[1.,1.,y]] {
            assert_eq!(aw_contact(0,0,x1,y1,t).unwrap(),y.is_finite());
        }
        let phase=match i%4 {0=>PointerPhase::Down,1=>PointerPhase::Move,2=>PointerPhase::Up,_=>PointerPhase::Cancel};
        let released=i%11==0;
        let event=AppleDeviceEvent::Pointer{phase,at:[y,y]};
        reference.apply_batch(&[(HostTime(0),Message::Device{event,released})]);
        aw_touch(&mut touch,(i%4) as u32,released,y,y).unwrap();
        assert_eq!(reference.contact.is_some(),touch.down);
        if let Some([a,b])=reference.contact {wide(a,touch.x);wide(b,touch.y);}
        count+=1;
    }
    count
}

fn aw_generated_history(seed:u64, saved:&mut [crate::k::AwAnchorRow;1], state:&mut crate::k::AwHistory, last:&mut Option<WorldAnchor>) {
    use crate::k::*;
    let x=f32::from_bits(seed as u32);
    let a=WorldAnchor{id:(seed>>32) as u32,screen_x:x,screen_y:-x,depth:x,visible:seed&1==0};
    let next=if seed&2==0 {last.unwrap_or(a)}else{a};
    let row=AwAnchorRow{id:next.id,screen:AwScreen{x:next.screen_x,y:next.screen_y},depth:next.depth,visible:next.visible as u8};
    let different=Some(next)!=*last;
    assert_eq!(aw_history(state,saved,&[row]).unwrap(),u32::from(different),"anchor {seed}");
    if different {*last=Some(next);}
    assert_eq!(saved[0].id,next.id);
    assert_eq!(saved[0].depth.to_bits(),next.depth.to_bits());
}
