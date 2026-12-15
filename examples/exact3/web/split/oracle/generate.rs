include!(env!("BINDINGS"));
include!(env!("REFERENCE"));
struct Census;

fn main() {
    let mut seed = 0x739bd18au32;
    let mut dst = vec![0u8; 1024];
    let mut counts = [0usize; 4];
    let atoms: &[&[u8]] = &[
        b"",b"f();",b"\n",b"/* } */",b"<script>",b"})();</script>",b"{x:[()]}",
        "π".as_bytes(),b"'\\'",b"\0",b"\xff",b"\x80",b"\xe2\x80",b"\xf4\x90\x80\x80",
    ];
    let mut input=vec![];
    for i in 0..1_000_000 {
        let mut next = || {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize
        };
        input.clear();
        let len=expr::SCRIPT_START.len();
        let head=if i%7==1 {next()%len} else {len};
        input.extend_from_slice(&expr::SCRIPT_START.as_bytes()[..head]);
        for _ in 0..next()%12 {
            input.extend_from_slice(atoms[next()%atoms.len()]);
        }
        if i%4==1 {input.push((i/4) as u8)}
        let suffix=if i%7==2 {next()%SCRIPT_END.len()} else {SCRIPT_END.len()};
        input.extend_from_slice(&SCRIPT_END.as_bytes()[..suffix]);
        let expected=std::str::from_utf8(&input).map_err(|_|-2)
            .and_then(|src|route_module(src,&Census).map_err(|_|-3));
        let cap=match (&expected,i%3) {
            (Ok(s),0)=>s.len()-1,
            (Ok(s),1)=>s.len(),
            _=>dst.len()-1
        };
        dst[cap]=0xa5;
        let actual=ffi::web_split_module(&input,0,&mut dst[..cap]).unwrap();
        let (class,status)=match expected {
            Err(code)=>(if code==-2 {2} else {3},code),
            Ok(s) if s.len()>cap=>(1,-1),
            Ok(s)=>{
                assert_eq!(&dst[..s.len()],s.as_bytes(),"case {i}: {input:?}");
                (0,s.len() as i64)
            }
        };
        assert_eq!(actual,status,"case {i}: {input:?}");
        assert_eq!(dst[cap],0xa5);
        counts[class]+=1;
    }
    println!("{counts:?}");
}
