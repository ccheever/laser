fn name_error(code:u32,want:Kind,have:u32,name:&str,arg:&str)->Fault{
    let n=name.len()+arg.len()+192;
    let (mut msg,mut fix,mut ends)=(vec![0;n],vec![0;n],[0;2]);
    let id=ab_bridge::ab_name_error(code,want as u32,have,name.as_bytes(),arg.as_bytes(),
        &mut msg,&mut fix,&mut ends).unwrap();
    assert_ne!(id,0);
    msg.truncate(ends[0] as usize);
    fix.truncate(ends[1] as usize);
    Fault{id:["","A-missing","A-kind","A-collision","A-rect","A-fact"][id as usize],
        message:String::from_utf8(msg).unwrap(),nearest:None,fix:String::from_utf8(fix).unwrap()}
}
