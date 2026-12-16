fn session_vectors() {
    use exact_android_session::*;
    use exact_core_plan::Links;
    use std::sync::mpsc;
    let bytes=contract::compile(include_str!("../tests/fixtures/static-text.contract")).unwrap().encode();
    let app=app_create(&bytes,"files".into(),"cache".into()).unwrap();
    const LINKS: Links=Links{routes:None,data:None,fetches:None,..exact_core_link::DYNAMIC};
    for (w,h,d,f) in [(780.,1440.,2.,1.),(0.,720.,1.,1.),(1.,0.,1.,1.),(1.,1.,0.,1.),(1.,1.,1.,0.),
        (1.,1.,1.,-1.),(1.,1.,f32::NAN,1.),(f32::MAX,1.,0.5,1.),(1.,1.,1.,f32::MAX)] {
        let result=session_create(&app,LINKS,17,w,h,d,f,[0;24],||{});
        println!("viewport\t{}\t{}\t{}\t{}\t{}",w.to_bits(),h.to_bits(),d.to_bits(),f.to_bits(),result.is_ok());
    }
    let (tx,rx)=mpsc::channel();
    let mut s=session_create(&app,LINKS,17,390.,720.,1.,1.,[0;24],move||{let _=tx.send(());}).unwrap();
    let present=|s:&mut Session|{
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        session_drain(s).unwrap().revision.unwrap().unwrap()
    };
    let loan=present(&mut s);
    let h=loan.header;
    let key=loan.ticket^u128::from(h.revision);
    for (ticket,rev,generation) in [
        (loan.ticket^1,h.revision,h.generation),(loan.ticket^(1u128<<64),h.revision,h.generation),
        (loan.ticket,h.revision+1,h.generation),(loan.ticket,h.revision,h.generation+1),
        (loan.ticket,h.revision,h.generation)] {
        let posted=session_acknowledge(&mut s,ticket,rev,generation,0,false);
        let live=session_revision(&s,loan.ticket).is_ok();
        // Engine generations depend on concurrent worker startup. Preserve
        // the generation offset and both original comparison outcomes.
        let normalized=ticket^key;
        println!("settle\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",h.revision,1,normalized as u64,normalized>>64,rev,generation-h.generation+1,posted.is_ok(),live);
    }
    let press=[0,0xff,0xff,0xff,0xff];
    for phase in 0..3 {
        if phase==1 {
            let whole=present(&mut s);
            assert_eq!(whole.header.whole,1);
            let why=session_post_input(&mut s,&press).unwrap_err();
            println!("input\t1\t{}\t{}",hex(&press),hex(why.as_bytes()));
            session_acknowledge(&mut s,whole.ticket,whole.header.revision,whole.header.generation,0,true).unwrap();
        }
        for invalid in [&[][..], &[0,3], &[0,1,2,3,4,5], &[1,0], &[2],&press] {
            let why=session_post_input(&mut s,invalid).unwrap_err();
            println!("input\t{}\t{}\t{}",u32::from(phase==0),hex(invalid),hex(why.as_bytes()));
        }
    }
    session_destroy(&mut s).unwrap();
    assert!(session_destroy(&mut s).is_err());
}
