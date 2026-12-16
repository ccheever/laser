#![allow(dead_code,unused_imports)]
#[derive(Debug)]
pub enum Failure { Internal(String) }
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
type Result<T> = std::result::Result<T,Failure>;
mod order_file;
mod adapter;
fn reason(e:Failure)->String{ let Failure::Internal(s)=e; s }
fn parse(b:&[u8]){
    let oracle=order_file::ValidatedOrderFile::parse_bytes(b.to_vec(),"λ");
    let actual=adapter::ValidatedOrderFile::parse_bytes(b.to_vec(),"λ");
    assert_eq!(oracle.as_ref().map(|p|(p.bytes(),p.symbols())).map_err(|e|format!("{e:?}")),
        actual.as_ref().map(|p|(p.bytes(),p.symbols())).map_err(|e|format!("{e:?}")),"order {b:?}");
}
fn main(){
    for n in [4194303,4194304,4194305]{parse(&vec![b'a';n])}
    let mut state=1237001u32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);(state>>8) as usize};
    let units:&[&[u8]]=&[b"",b"# ",b"\n",b"\r\n",b"\t",b"arch:o:",b":",b"_main",b"z",b" ",b"\xff",b"\0","\u{2003}".as_bytes(),b"\xe0\x80",b"\xf1\x90","λ".as_bytes()];
    let addr:&[&[u8]]=&[b"0x0",b"0x+0",b"0xA",b"0xdeadBEEF",b"0xFFFFFFFFFFFFFFFF",b"0x10000000000000000",b" 0x3 ",b"0X1",b"",b"0x+",b"0xff",b"0x0000000000000000000000001"];
    let symbols=["_main","z","λ","�","","a b","x","_","_main]","a "," z","a\u{2003}b","a\0\x01","0123456789abcdefλ🦀0123456789abcdef"];
    let mut parses=0;
    let mut maps=0;
    let mut resolved=0;
    for i in 0..1_000_000u32{
        let mut b=Vec::new();
        for _ in 0..next()%10{ b.extend_from_slice(units[next()%units.len()]); }
        if i%3==0{ b.push(i as u8) }
        parse(&b);
        parses+=1;
        let mut map=b"# Symbols:\n".to_vec();
        let mut asked=vec![];
        let headers:&[&[u8]]=&[b"# Symbols: \n",b"# Symbols:\r\r\n",b"# Symbols:X\n",b"# Symbols\n",b"# Symbols:\r\n",b"# Symbols:\n"];
        if i%4==0 {map.extend_from_slice(headers[next()%headers.len()])}
        for j in 0..1+next()%5{
            if next()%10==0{map.extend_from_slice(b"# Dead Stripped Symbols:\n")}
            if next()%6==0{map.extend_from_slice(b"# Symbols:\r\n")}
            map.extend_from_slice(addr[next()%addr.len()]);
            map.extend_from_slice(if next()%9==0{b"\t0\t["}else{b"\t0\t[ 2] "});
            let name=symbols[next()%symbols.len()];
            if next()%5==0{map.push(i as u8)}else{map.extend_from_slice(name.as_bytes())}
            if next()%8==0{map.extend_from_slice(b"\tmore")}
            if next()%3==0{map.push(13)}
            map.push(10);
            if j==0||next()%2!=0{asked.push(name.to_owned())}
        }
        if i%7==0 {map.extend_from_slice(&b)}
        if i%5==0 {asked.reverse()}
        let r=order_file::verify_link_map_order(&map,&asked).map_err(reason);
        let k=adapter::verify_link_map_order(&map,&asked).map_err(reason);
        assert_eq!(r,k,"case {i} map {map:?} asked {asked:?}");
        let w=adapter::windowed(&map,&asked,12+next()%36).map_err(reason);
        assert_eq!(r,w,"wide {i} map {map:?} asked {asked:?}");
        if r.is_ok(){resolved+=1}
        maps+=1;
    }
    println!("{{\"parse\":{parses},\"map\":{maps},\"windowed_maps\":{maps},\"resolved\":{resolved}}}");
}
