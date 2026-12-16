// Conversion of a completed FormaRead. All handles are local to b.
fn word(b:&[u8],i:usize)->usize {
    u32::from_le_bytes(b[i..i+4].try_into().unwrap()) as usize
}
fn text_at(b:&[u8],at:usize)->String {
    String::from_utf8(b[at+4..at+4+word(b,at)].to_vec()).unwrap()
}
fn field_at(b:&[u8],at:usize)->String {text_at(b,word(b,at))}
fn optional_at(b:&[u8],at:usize)->Option<String> {
    (word(b,at)!=0).then(||field_at(b,at))
}
fn links(b:&[u8],list:usize)->impl Iterator<Item=usize>+'_ {
    let mut cur=word(b,list+4);
    (0..word(b,list)).map(move |_| {
        assert_ne!(cur,0);
        let row=cur;
        cur=word(b,cur);
        row
    })
}
fn scope_at(b:&[u8],at:usize)->Scope {
    match word(b,at){
        0=>Scope::Base,
        1=>Scope::Scheme(word(b,at+4)!=0),
        2=>Scope::Axis(field_at(b,at+4),field_at(b,at+8)),
        _=>unreachable!("unknown DTCG scope")
    }
}
fn read_at(b:&[u8])->Result<Read,String>{
    match word(b,0){
        0=>(),
        1=>return Err(String::from_utf8(b[4..].to_vec()).unwrap()),
        _=>unreachable!("unknown DTCG answer"),
    }
    let defs=links(b,word(b,4)).map(|row|{
        let d=word(b,row+4);
        let mut at=word(b,d+16);
        Def{
            file:field_at(b,d+4),path:field_at(b,d+8),ty:optional_at(b,d+12),
            value:super::json_at(b,&mut at),refused:optional_at(b,d+20)
        }
    }).collect();
    let layers=links(b,word(b,8)).map(|row|Layer{
        scopes:links(b,word(b,row+4)).map(|item|scope_at(b,word(b,item+4))).collect(),
        defs:(word(b,row+8)..word(b,row+12)).collect(),
    }).collect();
    let unused=links(b,word(b,12)).map(|r|(word(b,r+4),field_at(b,r+8))).collect();
    let written=links(b,word(b,16)).map(|r|(
        (field_at(b,r+4),optional_at(b,r+8)),
        links(b,r+12).map(|item|field_at(b,item+4)).collect()
    )).collect();
    let dims=links(b,word(b,20)).map(|r|(
        field_at(b,r+4),links(b,r+8).map(|item|field_at(b,item+4)).collect()
    )).collect();
    Ok(Read{defs,layers,unused,written,dims,flat:word(b,24)!=0})
}

fn u(b:&mut Vec<u8>,n:u32){b.extend(n.to_le_bytes());}
fn sources(files:&[(String,String)])->Vec<u8>{
    let mut s=Vec::new();
    u(&mut s,files.len().try_into().unwrap());
    for (key,value) in files {
        for t in [key,value] {u(&mut s,t.len().try_into().unwrap());s.extend(t.as_bytes());}
    }
    s
}

fn read(files:&[(String,String)])->Result<Read,String>{
    let s=sources(files);
    let mut room=s.len().max(1024);
    crate::budget::import_loan(|state|loop{
        let mut b=vec![0;room];
        let n=laser_forma::forma_dtcg_read(
            &s,state,&mut vec![0;room],&mut vec![0;room/4],&mut vec![0;room/4],
            &mut vec![0;room],&mut vec![0;room],&mut vec![0;room],&mut b,
        ).unwrap();
        if n!=u32::MAX{return read_at(&b[..n as usize]);}
        room=room.checked_mul(2).unwrap();
    })
}

fn segment(raw:&str)->String{
    crate::text(|b|laser_forma::forma_dtcg_name(0,raw.as_bytes(),b).unwrap())
}
fn ident(raw:&str)->String{
    crate::text(|b|laser_forma::forma_dtcg_name(1,raw.as_bytes(),b).unwrap())
}
fn alias(value:&Value)->Option<Result<String,String>>{
    let mut s=vec![0;4];
    json_wire(value,&mut s);
    let b=crate::loan(|b|laser_forma::forma_dtcg_node(3,&s,b"#",&mut [],b).unwrap());
    let tag=word(&b,0);
    let text=String::from_utf8(b[4..].to_vec()).unwrap();
    match tag{0=>None,1=>Some(Ok(text)),2=>Some(Err(text)),_=>unreachable!()}
}

fn is_dark(raw:&str)->bool {
    laser_forma::forma_dtcg_class(raw.as_bytes(),true).unwrap()!=0
}
fn kind(ty:Option<&str>)->Kind{
    let tag=laser_forma::forma_dtcg_class(ty.unwrap_or_default().as_bytes(),false).unwrap();
    match tag{
        // Kind labels
        _=>unreachable!(),
    }
}
