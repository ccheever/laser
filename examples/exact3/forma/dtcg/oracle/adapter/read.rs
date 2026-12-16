// Conversion of a completed FormaRead. All handles are local to b.
fn word(b:&[u8],i:usize)->usize {
    u32::from_le_bytes(b[i..i+4].try_into().unwrap()) as usize
}
fn text_at(b:&[u8],at:usize)->String {
    String::from_utf8(b[at+4..at+4+word(b,at)].to_vec()).unwrap()
}
fn field_at(b:&[u8],at:usize)->String {text_at(b,word(b,at))}
fn links(b:&[u8],list:usize)->impl Iterator<Item=usize>+'_ {
    let mut cur=word(b,list+4);
    (0..word(b,list)).map(move |_| {
        assert_ne!(cur,0);
        let row=cur;
        cur=word(b,cur);
        row
    })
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
        if n!=u32::MAX{
            return match word(&b,0){
                0=>Ok(Read(b)),
                1=>Err(String::from_utf8(b[4..n as usize].to_vec()).unwrap()),
                _=>unreachable!()
            }
        }
        room=room.checked_mul(2).unwrap();
    })
}
