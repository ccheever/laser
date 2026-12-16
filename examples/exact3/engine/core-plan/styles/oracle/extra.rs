pub fn extra() {
    for n in [0., -0., f64::NEG_INFINITY, f64::INFINITY, 1., 2.5, 6., 7., -2., 0.5,
        i64::MIN as f64, -(i64::MIN as f64), (i64::MIN as f64).next_down(),
        (-(i64::MIN as f64)).next_down()] {
        println!("level\t{}\t{}\t{}", n.to_bits(), valid_level(n), whole(&Value::Number(n)));
    }
    for url in ["", "/", "//", "/a", "//host", "relative", "https://a", "A:B", "z+9-.:", "#foo", 
        "mailto:x", "0:x", ":bad", "abc", "λ:ok", "a_:", "AZaz09+.-:", "a\u{b}:", "a :x"] {
        println!("href\t{}\t{}", hex(url), href(url));
    }
    let fixture=include_str!(concat!(env!("RUST_TREE"),"/engine/core-plan/tests/hello.rs"));
    for word in ["135%", "0%", "medium", "-1%", ".5%", "+1.2e2%", "1.%", "0.001%", "1e40%", "999999999%", "12", " 1%", "", "0.01%"] {
        if word=="135%" || word=="0%" { assert!(fixture.contains(word)); }
        font(Value::str(word), word, false);
    }
    for n in [0., -1., 22., 3355443., 3355443.25, f64::INFINITY, 1e-100] {
        font(Value::Number(n), "", true);
    }
    for word in ["1","-1","0","-0","-0.0","1e10","1.e4",".2","+.","+.25","4E-2","1e309","NaN","12 ","0.0003","","1e+","0012"] {
        for subtract in [false,true] {
            let value=Value::str(&format!("calc({word}px)"));
            let answer=exact_core_plan::math_px(&value,"calc(","px)",subtract);
            println!("math\t{}\t{subtract}\t{}",hex(value.as_str().unwrap()),answer.map(u64::from_le_bytes).unwrap_or(0x7ff8000000000000));
        }
    }
    for (kind,word) in [(1,"12px"),(1," 12rem "), (1,".25em"),(1,"50%"),(1,"0"),(1,"1."),(1,"2PX"),(1,"1e39px"),
        (1,"50vw"),(1,"calc(2px)"),(2,"12"),(2,"12px"),(2,"1e-42"),(2,"+1e99"),(2,"NaN"),(2,"inf"),
        (3," 1px red "), (3," "), (0,"#123456"),(0,"relative"),(0,"light-dark(#123456, #123456)"),(6,"serif")] {
        let p=plan(word,kind);
        let span=|s:&str| {
            let start=4+word.find(s).unwrap() as u64;
            ((start+s.len() as u64)<<32)|start
        };
        let answer=exact_core_plan::theme_fixed_literal(&p,"none").map_or(u32::MAX as u64,span);
        let any=(exact_core_plan::FULL_THEME.colour)(&p,"none").map_or(u32::MAX as u64,span);
        println!("literal\t{}\t{kind}\t{answer}\t{any}",hex(word));
    }
}

fn font(v:Value,word:&str,number:bool) {
    let body=BodyFont::from_points(16.).unwrap();
    let parsed=Size::parse(&v).and_then(|s| s.resolve(body).ok().map(|b|(s,b)));
    let (tag,payload,bits)=match parsed {
        None=>(3,0,0),
        Some((s,b))=>{
            let (tag,payload)=match s {
                Size::Host=>(0,0), Size::Fixed(n)=>(1,n.points().to_bits() as u64),
                Size::Share(p)=>(2,p.to_bits())
            };
            (tag,payload,b.points().to_bits())
        }
    };
    println!("font\t{number}\t{}\t{}\t{tag}\t{payload}\t{bits}",v.as_number().unwrap_or(0.).to_bits(),hex(word));
}
