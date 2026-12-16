#[allow(dead_code)]
mod motion;
fn check(s:&str,record:bool){
    let s=s.trim();
    let tokens=motion::split_top(s,' ',0).into_iter().filter(|(_,t)|!t.is_empty()).collect::<Vec<_>>();
    let roles=motion::literal_roles(&tokens,'\x01');
    let expected=tokens.iter().zip(&roles).flat_map(|(&(i,t),&(name,other))|[u32::try_from(i).unwrap(),u32::try_from(i+t.len()).unwrap(),name as u32+2*other as u32]).collect::<Vec<_>>();
    let mut dst=vec![0;expected.len()];
    let n=scope_ffi::cs_scope_literal_roles(s.as_bytes(),&mut dst).unwrap();
    assert_eq!(n as usize,tokens.len(),"{s:?}");
    assert_eq!(dst,expected,"{s:?}");
    if record{
        let hex=s.bytes().map(|b|format!("{b:02x}")).collect::<String>();
        println!("{} {}",hex,expected.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(" "));
    }
}
fn main(){
    if std::env::args().nth(1).as_deref()==Some("boundaries"){
        return boundaries(std::env::args().nth(2).unwrap().parse().unwrap());
    }
    let words=["1s","-0ms","1.2e-7s","-.1MS","fast","ease","STEPS(1, end)","spring(\x01)","'\x01'","\"spin\"","linear","\x01","\x01ms","\x01\x01","forwards","none","normal","alternate","2","infinite","-2","initial","running","paused","1e9999","2ss","项","unbalanced(","x)","--x","_","\0","\t"," ","\u{3000}"];
    for s in ["","a b","a  1s 2s 3s","1s ease 2 alternate both paused spin","1s ease 2 alternate both paused spin 1s","\x01 ease","\x01 ease spin","spin \x01 pulse","steps(\x01, end) linear","\x01ms linear","'\x01' ease","\x01\x01 ease","\x01 \x01 \x01 \x01 \x01 \x01 \x01 \x01 \x01", "1s 2s 3s","1s 2s 1x","x ) a ( b","a  b  c"]{check(s,true);}
    for s in words {check(s,true);}
    let n=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed=0x5f1492a8u32;
    for i in 0..n {
        let mut parts=vec![];
        for _ in 0..(i%5+1) {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            parts.push(words[(seed as usize>>8)%words.len()]);
        }
        check(&parts.join(" "),i<36);
    }
    println!("matched {n} generated inputs");
}

// Exercise the external byte loan before trimming. Keep UTF-8 error
// handling separate from the Rust motion API, whose input type is &str.
fn raw(raw:&[u8])->bool{
    let Ok(s)=std::str::from_utf8(raw) else {
        assert_eq!(scope_ffi::cs_scope_literal_roles(raw,&mut [0;9]).unwrap(),u32::MAX,"{raw:?}");
        return false;
    };
    let lead=s.len()-s.trim_start().len();
    let tokens=motion::split_top(s.trim(),' ',lead).into_iter().filter(|(_,t)|!t.is_empty()).collect::<Vec<_>>();
    let roles=motion::literal_roles(&tokens,'\x01');
    let mut dst=vec![0;tokens.len()*3];
    assert_eq!(scope_ffi::cs_scope_literal_roles(raw,&mut dst).unwrap() as usize,tokens.len(),"{s:?}");
    for (((at,t),(name,other)),triple) in tokens.into_iter().zip(roles).zip(dst.chunks_exact(3)){
        assert_eq!(triple,[u32::try_from(at).unwrap(),u32::try_from(at+t.len()).unwrap(),u32::from(name)+2*u32::from(other)],"{s:?}");
    }
    true
}

fn boundaries(n:usize){
    use contract_syntax::{Expr,Node,Span,parse,resolve_clock_timelines_in,scope::STATUS_CALLS};
    let mut file=parse("component App\n  view\n    text \"a\" animation-timeline=P\n").unwrap();
    let mut names=std::collections::HashMap::new();
    let mut seed=0x75af3407u32;
    let mut invalid=0;
    let mut refused=0;
    let mut count=0;
    let keys=["auto","NONE","Initial","unset","InHerit","revert","revert-layer","revert-layer!","a","P","timeline","項","\0","\u{3000}"];
    for i in 0..n{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let b=seed.to_le_bytes();
        let data=match i%8 {
            0=>vec![i.to_le_bytes()[1]],
            1=>b[..].to_vec(),
            2=>vec![b[0],128,128],
            3=>vec![244,b[0],b[1],b[2]],
            4=>format!(" \t steps(({},\n {}), end) {}s \r",b[0],b[1],b[2]).into_bytes(),
            5=>format!("\u{2002}{} \x01 {}ms \n",b[0],b[3]).into_bytes(),
            6=>format!("{}x{} a", "(".repeat(usize::from(b[0])), ")".repeat(usize::from(b[1]))).into_bytes(),
            _=>vec![b[2]%32,32,b[3]%32],
        };
        if !raw(&data){invalid+=1;}
        let key=if b[0]<96 {STATUS_CALLS[usize::from(b[1])%STATUS_CALLS.len()].to_owned()}
            else if b[0]<224 {keys[usize::from(b[2])%keys.len()].to_owned()}
            else {format!("P{seed}")};
        assert_eq!(scope_ffi::cs_scope_status(key.as_bytes()).unwrap(),STATUS_CALLS.contains(&key.as_str()),"{key:?}");
        let quoted=b[3]&1!=0;
        let visible=b[3]&2!=0;
        names.clear();
        let lookup=if quoted {key.trim()} else {&key};
        if visible{names.insert(lookup.to_owned(),"long".to_owned());}
        let Node::Element{attrs,..}=&mut file.components[0].view[0] else {unreachable!()};
        let span=Span::point(2,1);
        attrs[0].value=if quoted{Expr::Str(key.clone(),span)}else{Expr::Ident(key.clone(),span)};
        let expected=match resolve_clock_timelines_in(&mut file,&names) {
            Err(e)=>{assert_eq!(e.id,"contract-timeline-quoted");refused+=1;2}
            Ok(())=>{
                let Node::Element{attrs,..}=&file.components[0].view[0] else {unreachable!()};
                u32::from(matches!(&attrs[0].value,Expr::Str(t,_) if t=="-exact-clock(long)"))
            }
        };
        assert_eq!(scope_ffi::cs_clock_decide(lookup.as_bytes(),quoted,visible,false).unwrap(),expected,"{key:?} {visible} {quoted}");
        count+=1;
    }
    println!("compared {count} invalid {invalid} quoted {refused}");
}
