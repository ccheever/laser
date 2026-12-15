include!(env!("REFERENCE"));
include!(env!("BINDINGS"));
use reach::EdgeMargin as Margin;

fn pack(m:Option<Margin>) -> (u32,u64,u64) {
    match m {
        None => (0,0,0),
        Some(Margin::StartOnly(None)) => (8,0,0),
        Some(Margin::Uniform([(x,a),(y,b)]) | Margin::StartOnly(Some([(x,a),(y,b)]))) =>
            (1+2*a as u32+4*b as u32+8*matches!(m,Some(Margin::StartOnly(_))) as u32,x.to_bits(),y.to_bits())
    }
}

fn hex(bytes:&[u8])->String {
    use std::fmt::Write;
    let mut s=String::new();
    for b in bytes {write!(&mut s,"{b:02x}").unwrap();}
    s
}

fn parse(bytes:&[u8], record:bool) {
    let m=std::str::from_utf8(bytes).ok().and_then(Margin::parse);
    let (tag,a,b)=pack(m);
    let mut dst=[0;2];
    let actual=ffi::web_margin_parse(bytes,&mut dst).unwrap();
    assert_eq!((actual,dst),(tag as i32,[a,b]),"{bytes:?}");
    if let Some(m)=m {
        assert_eq!(ffi::web_margin_nonzero(tag,a,b).unwrap(),m.nonzero());
        assert_eq!(ffi::web_margin_parse(bytes,&mut dst[..1]).unwrap(),-1);
    }
    if record {println!("m {} {tag} {a} {b}",hex(bytes));}
}

fn fuzz() {
    let mut seed=19583u32;
    let mut pick=|n:usize| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize%n};
    let spaces=[""," ","\x0b","\t\n","\r","\x0c","\u{a0}"];
    let units=["px","PX","pX","%","","px%","em"];
    let numbers=["0","-0","-1","1e999","-1e-999","NaN","inf","1.","+.5","1e","", "2.2250738585072014e-308"];
    for _ in 0..1_000_000 {
        let mut s=spaces[pick(7)].to_owned();
        for _ in 0..1+pick(3) {
            if pick(3)==0 {s.push_str(&format!("{}.{}e-{}",pick(1000),pick(10000),pick(350)));}
            else {s.push_str(numbers[pick(numbers.len())]);}
            s.push_str(units[pick(7)]);
            if pick(4)!=0 {s.push_str(spaces[pick(7)]);}
        }
        let mut bytes=s.into_bytes();
        if pick(7)==0 {bytes.push(pick(256) as u8);}
        parse(&bytes,false);
    }
    println!("1000000");
}

fn main() {
    if std::env::args().nth(1).is_some(){return fuzz()}
    for s in EDGES.iter().copied().chain(["","1","%","px","0PX","12pX 8%","-0%","2.25px 0%","3.%","-1px","1e-3px","-1e-999px","1e999%","NaN%","infpx","\t+3px\n4%\r","1px 2px 3px","1px\x0b2px","épx","1% bad","1% \x0c","5e-324px"]) {
        parse(s.as_bytes(),true);
    }
    parse(&[255],true);
    let mut buf=vec![0;65536];
    scripts(&mut buf);
    for (i,m) in [None,Some(Margin::default()),Margin::parse("0px 50%"),Some(Margin::start_only(None)),Some(Margin::start_only(Margin::parse("12.5% -0px")))].into_iter().enumerate() {
        let (tag,a,b)=pack(m);
        assert_eq!(ffi::web_margin_start_only(tag).unwrap(),pack(Some(Margin::start_only(m))).0);
        assert_eq!(ffi::web_margin_uniform(tag).unwrap(),pack(m.and_then(Margin::uniform)).0);
        for flags in 0u32..128 {
            let bit=|mask:u32| flags&mask!=0;
            let expected=reach::runtime(bit(1),bit(2),bit(4),(bit(8),bit(16)),bit(32),bit(64),m);
            let n=expected.len();
            let actual=ffi::web_reach_runtime(flags,tag,a,b,&mut buf[..n]).unwrap();
            assert_eq!(actual,n as i64,"flags={flags}, tag={tag}");
            assert_eq!(std::str::from_utf8(&buf[..n]).unwrap(),expected,"flags={flags}, tag={tag}");
            assert_eq!(ffi::web_reach_runtime(flags,tag,a,b,&mut buf[..n-1]).unwrap(),-1);
            if [2,33,93,127].contains(&flags) || flags==i as u32 {
                println!("r {flags} {tag} {a} {b} {}",hex(expected.as_bytes()));
            }
        }
    }
}

fn scripts(buf:&mut [u8]) {
    let mut seed=8192u32;
    let full=(1<<25)-1;
    let mut cases=vec![(6,14),(10,14),(0,14),(10,0),(6|(1<<20)|(3<<23),1),(full,1023),(full,1022),(0x140b2d,234),(0x198c65a,789)];
    let kept=cases.len();
    for _ in 0..128 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((seed&full,seed.rotate_left(14)&1023));
    }
    for (i,(mask,opts)) in cases.into_iter().enumerate() {
        let m=[None,Margin::parse("0px"),Some(Margin::default()),Margin::parse("5% 8px")][i%4];
        let (tag,a,b)=pack(m);
        let bit=|i:u32| opts&(1u32<<i)!=0;
        let selection=list_window::Selection::unpack(mask,m);
        let expected=list_window::runtime(bit(0),(bit(1),bit(2)),bit(3),selection,bit(4),bit(5),bit(6),(bit(7),bit(8),bit(9))).unwrap();
        let n=ffi::web_window_runtime(mask,opts,tag,a,b,buf).unwrap();
        let got=&buf[..usize::try_from(n).unwrap()];
        if got!=expected.as_bytes() {
            let loc=got.iter().zip(expected.as_bytes()).take_while(|(x,y)|x==y).count();
            let around=|s:&[u8]| String::from_utf8_lossy(&s[loc.saturating_sub(50)..(loc+120).min(s.len())]).into_owned();
            panic!("case {i} mask={mask} opts={opts} at {loc}:\nK {}\nR {}",around(got),around(expected.as_bytes()));
        }
        if i<kept {println!("w {mask} {opts} {tag} {a} {b} {}",hex(expected.as_bytes()));}
    }
}
