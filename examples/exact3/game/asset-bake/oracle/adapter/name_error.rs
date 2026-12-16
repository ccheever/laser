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

fn bake_issue(code:u32,flags:u32,line:u32,first:u64,second:u64,name:&str,arg:&str,file:&str)->(Fault,u32){
    let mut msg=vec![0;192+name.len()+arg.len()+file.len()];
    let (mut fix,mut ends)=([0;96],[0;3]);
    let id=ab_bridge::ab_bake_issue(code,flags,line,first,second,name.as_bytes(),arg.as_bytes(),
        file.as_bytes(),&mut msg,&mut fix,&mut ends).unwrap();
    assert_ne!(id,0);
    let id=["","A-setting","A-missing","A-model-picture","A-syntax","A-collision","A-budget","A-model"][id as usize];
    msg.truncate(ends[0]as usize);
    (Fault::new(id,String::from_utf8(msg).unwrap(),std::str::from_utf8(&fix[..ends[1]as usize]).unwrap()),ends[2])
}
