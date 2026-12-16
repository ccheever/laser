#[allow(dead_code)]
mod motion;
fn check(s:&str,record:bool){
    let s=s.trim();
    let tokens=motion::split_top(s,' ',0).into_iter().filter(|(_,t)|!t.is_empty()).collect::<Vec<_>>();
    let roles=motion::literal_roles(&tokens,'\x01');
    let expected=tokens.iter().zip(&roles).flat_map(|(&(i,t),&(name,other))|[i as u32,(i+t.len()) as u32,name as u32+2*other as u32]).collect::<Vec<_>>();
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
    eprintln!("matched {n} generated inputs");
}
