// Linked at the end of the unchanged reference module for private observations.
pub fn probe() {
    use GestureProgramEvent::*;
    let mut session=AppleGestureSession::default();
    let mut seed=0x69a41b2du32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    for _ in 0..40 {
        let mut ev=vec![];
        for _ in 0..rand()%8{
            let node=(rand()%5) as u64;
            ev.push(match rand()%6{
                0=>Haptic(HapticCue{node,kind:HapticKind::Selection}),
                1=>Haptic(HapticCue{node,kind:HapticKind::ImpactLight}),
                2=>Haptic(HapticCue{node,kind:HapticKind::ImpactMedium}),
                3=>Haptic(HapticCue{node,kind:HapticKind::Commit}),
                4=>Commit(GestureCommit{node,kind:GestureCommitKind::SwipeRight}),
                _=>Commit(GestureCommit{node,kind:GestureCommitKind::SwipeLeft}),
            });
        }
        print!("queue");
        for e in &ev {
            match e {
                Haptic(h)=>print!(" {}:{}",h.node,h.kind as u32),
                Commit(c)=>print!(" {}:{}",c.node,c.wire_id()),
                _=>unreachable!(),
            }
        }
        let state=session.record_events(ev);
        let id=(rand()%6) as u64;
        if id!=5{session.detach_node(id);}
        let limit=rand()%5;
        let mut buf=[99;5];
        let n=unsafe{exact_gesture_take_haptics((&raw mut session).cast(),buf.as_mut_ptr(),limit as usize)};
        print!(" | {state} {id} {limit} |");
        for x in &buf[..n]{print!(" {x}");}
        print!(" |");
        for c in session.take_haptics(){print!(" {}:{}",c.node,c.kind as u32);}
        print!(" |");
        for c in session.take_commits(){print!(" {}:{}",c.node,c.wire_id());}
        println!();
    }
    extern "C" fn query(ctx:*mut c_void,_:u32,dst:*mut f64)->bool{
        unsafe{core::ptr::copy_nonoverlapping(ctx.cast::<f64>(),dst,9)};
        true
    }
    for i in 0..9{
        for x in [0.,-1.,1.,f64::MIN_POSITIVE,f64::NAN,f64::INFINITY,f64::NEG_INFINITY]{
            let mut g=[1.;9];
            g[i]=x;
            println!("port {i} {} {}",x.to_bits(),reorder_viewport(query,g.as_mut_ptr().cast(),1).is_some());
        }
    }
    for n in [0,1,999,1000,1024,1030]{
        let kind=GestureCommitKind::ReorderDrop(Box::new(exact_motion::gesture::ReorderDropCommit{
            item_key:"X".repeat(n),before_key:None,from_list_id:"tasks".into(),to_list_id:"items".into()
        }));
        println!("drop {} {}",kind.format_payload().len(),format_commit_payload(&kind).is_some());
    }
    for i in 0..7{
        for x in [0.,f64::NEG_INFINITY,f64::NAN]{
            let mut s=AppleGestureSession::new();
            let ok=unsafe{exact_gesture_observe_style((&raw mut s).cast(),4,i,x,0.,0.)};
            println!("style {i} {} {ok}",x.to_bits());
        }
    }
    for (z,w,lab) in [(0.,0.,false),(-0.,0.,false),(1.,0.,false),(0.,1.,false),(0.,0.,true)]{
        let mut s=AppleGestureSession::new();
        let base=Value::new(10.,12.);
        assert!(s.observe(3,Property::Translate,base,0.));
        let target=s.engine.target(3,Property::Translate).unwrap();
        assert_eq!(target,base);
        let value=Value{z,w,oklab:lab,..base};
        let ok=s.observe_when_idle(3,Property::Translate,value,1.);
        println!("idle {} {} {lab} {ok}",z.to_bits(),w.to_bits());
    }
    for dsl in ["detents(translate, 0, 300, 600, resistance=0.2, scroll=yield)","swipe(right, knee=64, scroll=block)","height-drag(min=0, max=160, detents=0 64 160)","photo-transform(min-scale=0.6, max-scale=3.0)","detents(translate, -240, -120, 0, resistance=0.2, scroll=handoff)"]{
        let mut s=AppleGestureSession::new();
        let p=s.register_dsl(10,dsl).unwrap()[0];
        let g=s.primary_gesture_id(p).unwrap();
        for (i,axes) in [ScrollAxes::None,ScrollAxes::Horizontal,ScrollAxes::Vertical,ScrollAxes::Both,ScrollAxes::None].into_iter().enumerate(){
            let d=s.runtime.arena().scroll_arbitration(g,axes).unwrap();
            let bits=unsafe{exact_gesture_scroll_arbitration((&raw mut s).cast(),g.0,i as u32)};
            println!("scroll {i} {} {} {} {} {bits}",axes as u32,d.allow_simultaneous,d.require_scroll_failure,d.block_scroll_intercept);
        }
    }
}
