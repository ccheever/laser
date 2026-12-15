fn diag(d:&Diagnostic)->Vec<u8>{
    let mut b=vec![];u(&mut b,d.line);u(&mut b,d.col);string(&mut b,d.id);string(&mut b,&d.message);b
}
fn words<'a>(v:impl IntoIterator<Item=&'a str>)->(Vec<u8>,Vec<u8>){
    let mut s=vec![];let mut ends=vec![];
    for part in v{s.extend(part.as_bytes());u(&mut ends,s.len() as u32)}
    (s,ends)
}
fn option(s:Option<String>)->Vec<u8>{
    let mut b=vec![];if let Some(x)=s{u(&mut b,1);b.extend(x.as_bytes())}
    b
}
fn stylesheet(s:&str){
    let (blocks,deep)=import::css_read(s);
    row(0,s.as_bytes(),&[],&encode_blocks(&blocks,&deep));
    row(1,s.as_bytes(),&[],import::strip_comments(s).as_bytes());
    for d in deep{
        let mut x=vec![];u(&mut x,d.line as u32);x.extend(d.why.as_bytes());
        row(8,d.prelude.as_bytes(),&x,&import::source_read(&[],&[d.clone()]).err().map_or(vec![],|v|diag(&v[0])))
    }
}
thread_local!{static ASK:std::cell::RefCell<Vec<u8>>=Default::default()}
pub(crate) fn ask_literal(v:&str)->Option<String>{
    let answer=import::unfolded(v);
    ASK.with(|b|{let mut x=b.borrow_mut();string(&mut x,v);x.push(answer.is_none() as u8)});
    answer
}
fn basics(){
    for (prefix,parts) in [("theme",vec!["blue","500","","1.0"]),("2",vec!["","09"]),("",vec!["0","a","九"]),("",vec![""]),("",vec!["9","99","A","١"])]{
        let (s,x)=words(std::iter::once(prefix).chain(parts.iter().copied()));
        row(2,&s,&x,import::forma_name(prefix,&parts).as_bytes())
    }
    for s in ["","  ","　x  ' a   b' x\t\t y","a\\\"foo   x"," A  b  \"a \\\" aa   汉\"  c ","'unterminated    ","'\\'  x'    \\","a\u{85} \\b \r\nz"," \u{2003}🦭  "]{
        row(3,s.as_bytes(),&[],import::squash(s).as_bytes())
    }
    for (a,b,c) in [(0,0,0),(2,1,1),(2,0,1),(2,2,1),(usize::MAX,usize::MAX,0),(1,9999,11111)]{
        let mut s=vec![];
        for k in [a,b,c]{s.extend(k.to_le_bytes())}
        row(4,&s,&[],&import::counted(a,b,c).err().map_or(vec![],|v|diag(&v[0])))
    }
    for s in ["","red","currentColor","#f00","rgb( 255 0 0 )","\t hsl(0  75% 40%)\n",
        "rgb(none None NONE)","oklch(none .2 none)","rgb(none 1 2)","rgb(0 0 0 / none)",
        "none","nothing","bogus","var(--name)","light-dark(#fff,#000)","transparent","color(display-p3 1 0 0)"]{
        let want=import::colour_literal(s);
        row(5,s.as_bytes(),&ASK.with(|b|b.take()),&option(want));
        let probe=format!("forma probe\n\ntheme\n  probe = {s}\n");
        let mut x=vec![];string(&mut x,&probe);
        match crate::check(&probe,&Vocab::default()){
            Ok(_)=>u(&mut x,1),
            Err(ds)=>if let Some(d)=ds.first(){u(&mut x,2);x.extend(d.message.as_bytes())}else{u(&mut x,3)}
        }
        row(6,s.as_bytes(),&x,&option(import::unfolded(s)));
    }
    for n in [31,32,33,79,80,81,4095,4096,4097]{
        let key="字".repeat(n.min(81));
        for v in ["v".repeat(n),"(".repeat(n.min(33))]{
            let err=import::source_bound([(key.as_str(),v.as_str())]).err().map_or(vec![],|e|diag(&e[0]));
            row(7,key.as_bytes(),v.as_bytes(),&err)
        }
    }
    let mut seed=9143u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    for i in 0..88{stylesheet(&styles(i,&mut next))}
    for s in ["","@theme{}","@theme{ .x {}}","} --name:x; body{ a:1;--x:a; .a {--a:\";\"}--b: ]}",
        ":root{ --x: {}; --a; --:1;  --w:foo(;);--z:val }",":root{--z: {; @z{} ; }; --y: 2 }",
        "/*\n*/.a{--a:';\\'/**/'; --c: 9 /* unterminated"," --xx { --k: 42; --bad\n : ☑ }","@theme{--x: {'k':false;"]{stylesheet(s)}
    stylesheet(&format!(".a{{--{}:{}}}","n".repeat(256),"x".repeat(4096)));
    stylesheet(&format!(".a{{--{}:1;--{}:2;}}","n".repeat(255),"m".repeat(256)));
    for a in [255,256,257]{
        stylesheet(&format!(".a{{--{}:0}}","v".repeat(a-2)))
    }
    for s in [format!("{{\"{}\":0}}","n".repeat(4097)),format!("[\"{}\"]","v".repeat(4097)),
        format!("{{\"{}\":0,\"{}\":0}}","a".repeat(4096),"b".repeat(4097)),
        format!("{{\"{}\":0,\"b\":0}}","a".repeat(4097)),
        format!("{{\"{}\":0,\"{}\":0}}","a".repeat(4097),"b".repeat(4098)),
        format!("{{\"a\":0,\"{}\":0}}","b".repeat(4097)),
        format!("{{\"{}\":\"{}\"}}","k".repeat(4097),"(".repeat(33)),
        format!("{{\"x\":\"{}\",\"x\":true}}","(".repeat(33))]{
        let ans=match import::dtcg_doc(&s,&|_|unreachable!()){
            Ok(_)=>json_answer(&s,true),Err(ds)=>{let mut b=vec![];u(&mut b,2);b.extend(diag(&ds[0]));b}
        };
        row(11,s.as_bytes(),&[],&ans)
    }
    for i in 0..160{
        let s=document(i,&mut next);
        row(9,s.as_bytes(),&[(i%2) as u8],&json_answer(&s,i%2==1))
    }
    for s in ["","null","[true,false,null,\"s\",1, -0.31]",r#"{"x":[],"y":{},"x":{"a":1},"b":2}"#,
        "[","{","\"","n","{\"a\"1}","[0 1]","{\"k\":2 3}","ty","$","\"\\i\"","1.","1e309","\"\\uZZZZ\"","\"\u{1}\"","{foo:0}",
        "\"\\udc00\"","[null,]","null true","\"\\uD801\"",&"[".repeat(128)]{
        row(9,s.as_bytes(),&[1],&json_answer(s,true))
    }
}
