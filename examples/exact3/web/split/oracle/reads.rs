// Differential for the two additional text readers. The exact library
// header and the lexical word predicate come from the pinned private bodies.
include!(env!("BINDINGS"));
include!(env!("REFERENCE"));

fn main() {
    let mut state=0xa48c176du32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223); (state>>8) as usize};
    let atoms:&[&[u8]]=&[b"",b"$",b"_",b"(",b")",b"\r\n",b"{}",b"=>",b"\0",b" ",b"this",
        b"new.target",b"arguments",b"x",b"9",b"/*",b"*/",b".",b"\xff",b"\xe2\x80",
        "π".as_bytes(),"漢".as_bytes(),"٣".as_bytes(),"🤔".as_bytes()];
    let mut wrapped=Vec::new();
    let mut input=Vec::new();
    let mut rows=Vec::new();
    let mut dst=vec![0;2048];
    let mut classes=[[0usize;4];2];
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..next()%17 {input.extend_from_slice(atoms[next()%atoms.len()]);}
        if i%5==0 {input.push((i/5) as u8);}
        if i%7==2 {input.extend_from_slice(b" this ");}
        if i%11==1 {input.extend_from_slice(b"new.target");}
        if i%13==0 {input.extend_from_slice(b"arguments");}
        if i%17==2 {input.extend_from_slice(b"\n()=>({a:[null, -2]})");}
        if i%101==0 {input.resize(1024,b'q');}
        wrapped.clear();
        let head=if i%8==0 {next()%HEAD.len()} else {HEAD.len()};
        wrapped.extend_from_slice(&HEAD.as_bytes()[..head]);
        if i%12==3 {wrapped[1]=b'X';}
        wrapped.extend_from_slice(&input);
        if i%6!=1 {wrapped.push(b'}');}
        let expected=std::str::from_utf8(&wrapped).map_err(|_|-2)
            .and_then(|s|arm_source(s).map_err(|_|-3));
        let cap=match (&expected,i%3) {
            (Ok(s),0)=>s.len()-1,
            (Ok(s),1)=>s.len(),
            _=>dst.len()-1,
        };
        dst[cap]=0xa5;
        let actual=ffi::web_split_arm_source(&wrapped,&mut dst[..cap]).unwrap();
        let (class,status)=match expected {
            Err(code)=>(if code==-2 {2} else {3},code),
            Ok(s) if s.len()>cap=>(1,-1),
            Ok(s)=>{
                assert_eq!(&dst[..s.len()],s.as_bytes(),"arm {i}: {wrapped:?}");
                (0,s.len() as i64)
            }
        };
        assert_eq!(actual,status,"arm {i}: {wrapped:?}");
        assert_eq!(dst[cap],0xa5);
        classes[0][class]+=1;
        // A parser-provided arrow nested inside inert containers has the
        // same result as the original arrow, regardless of nesting depth.
        rows.clear();
        for _ in 0..next()%10 {rows.extend([7,1,0,0,0]);}
        rows.extend([3,0,0,0,input.len() as u32]);
        let value=ffi::web_split_inert(&input,&rows).unwrap();
        let (class,answer)=match std::str::from_utf8(&input) {
            Err(_)=>(2,-2),
            Ok(s) if arrow(s)=>(0,1),
            Ok(_)=>(1,0),
        };
        assert_eq!(value,answer,"arrow {i}: {input:?}");
        classes[1][class]+=1;
    }
    println!("{classes:?}");
}
