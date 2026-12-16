extern crate alloc;
pub fn extra() {
    for x in [0.,-0.,1.,-1.,0.1,1e-300,1e200,1.25,f64::MIN,f64::MAX,f64::NAN,
              f64::INFINITY,f64::NEG_INFINITY,f64::from_bits(1)] {
        println!("format\t{}\t{}",x.to_bits(),hex(&format_number(x)));
    }
    stack_cases();
    scene_cases();
    for id in (0..=88u16).chain([u16::MAX]) {
        let v=exact_core_plan::open_style_supported(exact_core::style_ir::StylePropId(id));
        println!("open\t{id}\t{v}");
    }
    for text in ["", "1px", "-0px", "1Px 2%", "3% 4PX 5px", "1px 2px 3px 4px", "0 0 1%",
        "1", "0", "0e4", "0e-3", "1e-400", "-3.2e1px", "1e99px", "2px\u{b}3px",
        "\u{c}1px\t2px\n-3PX", "-5.0px 6% 0", "none", "0.1rem", "9999999px", "NaN%"] {
        let answer=parse_translate_parts_open(text).map(|(xy,p,z)|{
            [xy[0],xy[1],p[0],p[1],z].map(|f|f.to_bits().to_string()).join(",")
        });
        println!("axes\t{}\t{}",hex(text),answer.unwrap_or("-".into()));
    }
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

fn stack_cases() {
    use exact_plan::StackMemberKind::{Family, SansSerif};
    let mut b=PlanBuilder::new(1,1);
    let custom=b.font_family("Custom,Heavy",&[]);
    let quoted=b.font_family("serif",&[]);
    let last=b.font_family("Last",&[]);
    b.font_stack(&[(Family,Some(custom)),(SansSerif,None)]);
    b.font_stack(&[(Family,Some(quoted)),(Family,Some(custom)),(Family,Some(last))]);
    b.font_stack(&[(Family,Some(custom))]);
    let p=b.plan();
    for text in ["",",,", "system-ui","-Apple-System","UI-SANS-SERIF","sans-serif","ui-serif",
        "Serif","ui-monospace","monospace","ui-rounded","#0","#+1","+2","10","11","65535","65536",
        "00000000000000004","-1","#foo","\"Custom,Heavy\", sans-serif","'custom,heavy'","'serif'",
        "unknown, 'Custom,Heavy', serif","' serif ', 'Custom,Heavy', LAST","Last, unknown","'serif',foo",
        "serif, 'Custom,Heavy'","'missing', , \u{2003}sans-serif","''", " , \"  \",serif",
        "'serif", "sans-serif,foo", "unknown,unknown","'system-ui'","\t#8\n"] {
        let idx=font_family_stack(p,text).map_or(u32::MAX,u32::from);
        println!("stack\t{}\t{idx}",hex(text));
    }
}

fn scene_cases() {
    use exact_core::{vm::LayoutProgram,style_ir::StyleIr,layout_seam::{Constraints,LayoutKind}};
    let rules=[];
    let style=StyleIr::compile(&rules).unwrap().encode().unwrap();
    let encode=|bytes:&[u8]|->String { bytes.iter().map(|b|format!("{b:02x}")).collect() };
    for kind in [LayoutKind::Text,LayoutKind::AbsentText] {
        let mut program=LayoutProgram::new(Constraints::new(320,640));
        program.push(LayoutKind::Container,None,"",&rules).unwrap();
        program.push(kind,Some(0),"π",&rules).unwrap();
        program.push(kind,Some(0),"π",&rules).unwrap();
        println!("scene\t{}\t{}\t{}",kind as u32,encode(&style),encode(&program.compile().unwrap()));
    }
}
