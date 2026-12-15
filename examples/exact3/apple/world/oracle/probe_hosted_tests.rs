#[test]
fn aw_capture_hosted() {
    use crate::aw_bytes;
    let mut w=world(Seed::None);
    for (initial,has,owed,steps,last,target,hz) in [
        (false,false,false,0,0,T0,60),
        (true,true,false,0,T0,T0+100*MS,60),
        (true,false,true,5,T0,T0+MS,60),
        (true,true,true,0,T0,T0-1,60),
        (true,true,true,0,T0,T0+16_666_666,60),
        (true,true,true,0,T0,T0+16_666_667,60),
        (true,true,true,0,T0,T0+33_400_000,60),
        (true,true,true,0,T0,T0+66_666_667,60),
        (true,true,true,0,T0,T0+83_333_334,60),
        (true,true,false,4,T0,T0+MS,60),
        (true,true,false,2,T0,T0+50*MS,60),
        (true,true,false,5,T0,T0+20*MS,60),
        (true,true,false,u64::MAX,0,u64::MAX,u32::MAX),
        (true,true,true,0,0,4_999_999_999,1),
        (true,true,true,0,0,5_000_000_000,1),
    ] {
        w.initial_done=initial;
        w.last_tick=has.then_some(HostTime(last));
        w.away=if owed {MS} else {0};
        w.pending_steps=steps;
        w.sim_hz=NonZeroU32::new(hz).unwrap();
        let (n,began)=w.ticks_due(HostTime(target));
        println!("AW aw_tick_case(initial: {initial}, has: {has}, owed: {owed}, steps: {steps}, last: {last}, target: {target}, hz: {hz}, count: {n}, began: {}, remain: {}, mark: {})",began.0,w.pending_steps,w.last_tick.map_or(0,|v|v.0));
    }
    for origin in [Origin::Device,Origin::Wake,Origin::Tool,Origin::App] {
        let rank=origin_byte(origin);
        for text in ["{}","  { } ","{\"value\":1}","\u{2000}{ \n\"a\":0 } \n"] {
            println!("AW aw_origin_case(text: {}, rank: {rank}, expected: {})",aw_bytes(text.as_bytes()),aw_bytes(with_origin(text,origin).as_bytes()));
        }
        let bytes=Envelope::write(b"abc",b"\x01\x00",Some(WallTime(77)),u64::MAX-22,origin);
        println!("AW aw_wire_case(rank: {rank}, expected: {})",aw_bytes(&bytes));
    }
    let mut w=world(Seed::None);
    for x in [-1.5,-0.0078125,0.,0.0078125,1.0,120.,f64::NAN,f64::INFINITY,f64::NEG_INFINITY,1e50] {
        let p=w.pointer(PointerPhase::Down,[x,0.]);
        println!("AW aw_position(f64_from_bits({}))=={}",x.to_bits(),p.position[0] as u32);
    }
    for (kind,at) in [(1,5),(3,10),(2,20),(4,1_000_005),(1,2_000_000),(2,1_999_999)] {
        let (visible,active,mark,away)=(w.visible,w.active,w.absent_since,w.away);
        let event=match kind {1=>Event::Hide,2=>Event::Show,3=>Event::Interrupt,_=>Event::Restore};
        w.state(event,WallTime(at)).unwrap();
        println!("AW aw_absence_case(visible: {visible}, active: {active}, marked: {}, since: {}, away: {away}, kind: {kind}, at: {at}, shown: {}, running: {}, tracked: {}, next: {}, total: {})",mark.is_some(),mark.map_or(0,|x|x.0),w.visible,w.active,w.absent_since.is_some(),w.absent_since.map_or(0,|x|x.0),w.away);
    }
}

#[test]
fn aw_capture_rendered() {
    use std::sync::atomic::{AtomicUsize,Ordering};
    struct Surface(Option<usize>);
    impl WorldSurface for Surface {
        fn command_topic(&self)->&str { "cmd" }
        fn record(&mut self,_:&Sim)->Option<String> { self.0.map(|n| "x".repeat(n)) }
    }
    for size in [None, Some(0), Some(1), Some(65535), Some(65536), Some(65537), Some(65546)] {
        let mut session=exact_game_session::Session::new(0,0);
        session.make(|| Ok(exact_game_session::Origin::of::<Tallies>(
            ID,exact_game_core::data::encode(&()),1,|_|{}))).unwrap();
        let hosted=exact_game_hosted::HostedWorld::new(session,None).unwrap();
        let wakes=Arc::new(AtomicUsize::new(0));
        let count=wakes.clone();
        let sides=Sides::new(Arc::new(move || { count.fetch_add(1,Ordering::Relaxed); }));
        let mut world=ready(crate::RenderedWorld::from_hosted_with_surface(
            hosted,Surface(size),sides,None,WallTime(1)).unwrap());
        let mut out=String::new();
        let (status,seq)=match world.record(&mut out) {
            Ok(r)=>(u8::from(r.sequence.is_some()),r.sequence.unwrap_or(0)),
            Err(e)=>{assert!(e.0.contains("exceeds")); (2,0)}
        };
        if status==1 {assert_eq!(out.len(),size.unwrap());}
        assert!(world.record(&mut out).unwrap().sequence.is_none());
        println!("AW aw_render_case(present: {}, size: {}, status: {status}, sequence: {seq}, wake: {})",
            size.is_some(),size.unwrap_or(0),wakes.load(Ordering::Relaxed)!=0);
    }
}
