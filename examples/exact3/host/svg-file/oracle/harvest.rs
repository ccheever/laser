fn sniff(s: &[u8]) -> bool {
    let v=exact_svg_file::sniff(s);
    println!("VECTOR {v}:{}",s.iter().map(|b|format!("{b:02x}")).collect::<String>());
    v
}

#[test]
fn bounds() {
    for s in ["","<svg","<svg>","<svg\u{2005}","<!--","<?","<!doctype","<!-- --> <svg/>","<svg:svgx","<?x?><!doctype><svg/>"] {
        sniff(s.as_bytes());
    }
    for i in 4091..4094 {
        sniff(format!("{}<svg>"," ".repeat(i)).as_bytes());
    }
    sniff(format!("{}é<svg>"," ".repeat(4095)).as_bytes());
    let mut x=77u32;
    for _ in 0..32 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        sniff(&[60,115,118,103,(x>>24) as u8]);
    }
}
use exact_svg_file::{xml::{Tokens,Event},Error};
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn field(dst:&mut Vec<u8>,s:&str){
    dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend(s.as_bytes());
}
fn tokenize(s:&str)->Result<Tokens,Error>{
    let answer=exact_svg_file::xml::tokenize(s);
    let mut v=vec![];
    match &answer{
        Err(e)=>{v.push(255);v.extend(u32::try_from(e.line).unwrap().to_le_bytes());field(&mut v,&e.message);}
        Ok(t)=>{
            v.push(t.has_doctype as u8+2*t.has_cdata as u8);
            for ev in &t.events{
                match ev{
                    Event::Start{name,attrs,empty,line}=>{
                        v.push(1+*empty as u8);v.extend(u32::try_from(*line).unwrap().to_le_bytes());field(&mut v,name);
                        for (key,value) in attrs{v.push(4);field(&mut v,key);field(&mut v,value);}
                    }
                    Event::End{name,line}=>{v.push(3);v.extend(u32::try_from(*line).unwrap().to_le_bytes());field(&mut v,name);}
                    Event::Text(text)=>{v.push(5);field(&mut v,text);}
                }
            }
        }
    }
    println!("XML {}:{}",hex(s.as_bytes()),hex(&v));
    answer
}
fn natural(s:&[u8])->Option<exact_svg_file::Natural>{
    let n=exact_svg_file::natural(s);
    let mut v=vec![];
    if let Some(n)=n{
        v.push(n.width.is_some() as u8 + 2*n.height.is_some() as u8 + 4*n.view_box.is_some() as u8);
        let (w,h)=n.size();
        for f in [n.width.unwrap_or_default(),n.height.unwrap_or_default()].into_iter().chain(n.view_box.unwrap_or_default()).chain([w,h]){
            v.extend(f.to_le_bytes());
        }
    }
    println!("SIZE {}:{}",hex(s),hex(&v));
    n
}

#[test]
fn more(){
    for s in ["","x","<a","<a/","<a x>","<a x=z>","<a x='","<a>&","<a>&#xD800;","<a>&#1114112;","<a>&#X+10FFFF;&#000;+&lt;&gt;&quot;&apos;</a>","<a>&#x1f642;</a>","</","</x>","<!","<!DOCTYPE","<!doctype [>","<!--","<?","<![CDATA[","<a>\n\n</ a >","<!DOCTYPE a []><a/>","<svg><style>ab</style></svg>"]{
        let _=tokenize(s);
    }
    for u in ["","pt","mm","Q","cm","pc","px","in","em","rem","vw","%"] {
        natural(format!("<svg width=' 2.71 {u}' viewBox='5 x 2 7 11'/>").as_bytes());
    }
    for s in ["<svg:svg height='3px'/>","<svg width='0' width='3'/>","<svg width='1e90'/>","<svg viewBox='0 0 2 4 5'/>","<svg viewBox='0 0 inf 2'/>","<svg viewBox='0 0 0 2'/>","<svg width='&bad;'/>","<svg:svgfoo/>"]{
        natural(s.as_bytes());
    }
}

#[path="../src/css.rs"]
mod css;
#[test]
fn sheets(){
    for s in [
        ".cls-1{fill:#f00;stroke:none}\n/* c */ path{fill:#0f0}\n#mark{fill:#00f !important}\n.cls-1.cls-2{fill:#ff0}\ng > path{fill:#000}\n@import url(x.css);",
        "@keyframes spin { from { opacity: 1 } to { opacity: 0 } } .cls { fill: #c00 }\n@media (min-width: 1px) { .cls { fill: #0c0 } } rect { stroke: #00c }",
        "path{A: A; b:b; a: C} path,rect {x: 1; b: important!important!important;} /*",
        "path.cls-1#mark{fill:red}.cls-2.cls-1{a:b}.cls-1.no{fill:black}.cls-1#mark{X:y}",
        "path#x#y,.😃,é,#mark{a:x}.cls-1{a:y}.cls-1{a:final}",
        "path{a:b} path{a:c} .cls-1{d:e} @unclosed{",
    ]{
        for (tag,id,list) in [("path","mark","cls-1 cls-2"),("rect","","cls-1 cls-1"),("rect","","cls"),("é","","")]{
            sheet_case(s, tag, id, list);
        }
    }
}

fn sheet_case(s: &str, tag: &str, id: &str, list: &str) {
    let mut sheet=css::Sheet::default();
    let mut dropped=vec![];
    sheet.parse(s,&mut dropped).unwrap();
    let mut work=1000000;
    let matched=sheet.matching(tag,Some(id),&list.split_whitespace().collect::<Vec<_>>(),&mut work).unwrap();
    let winners=sheet.winners(&matched);
    let mut left=67108864;
    css::charge_applied(&winners,&mut left).unwrap();
    let mut bytes=vec![];
    for d in &dropped{field(&mut bytes,d);}
    for d in &matched{field(&mut bytes,sheet.name(d.0));field(&mut bytes,&d.1);}
    for (n,v) in winners{field(&mut bytes,n);field(&mut bytes,v);}
    println!("CSS {}:{}:{}:{}:{work}:{left}:{}",hex(s.as_bytes()),hex(tag.as_bytes()),hex(id.as_bytes()),hex(list.as_bytes()),hex(&bytes));
}
#[path="../src/values.rs"]
mod values;
#[test]
fn values_cases(){
    for s in ["", "Arial, serif", "Foo Bar, -Apple-System", "'serif', UI-ROUNDED", "'A,B',sans-serif", "inherit", "inherit sans", "Bad,","a,,b","12","a/*x*/b","\"\"","foo(4)","monospace extra", "Gill Sans, 游ゴシック体", "A\0B", "a\\31 2", "\\1f642 face", "\"abc\\\nxyz\"", "a\\", "'abc", "A\nB", "A,/*comment*/B", "initial","ui-serif","revert-layer", "a!","-1", "--A", "A_2","sans-serif/*", "serif\\,foo", "\\20 SERIF", "sans-serif\\ ", "TEST\\,serif", "serif\\,foo abc"]{
        let mut bytes=vec![];
        if let Some(list)=values::families(s){
            for (installed,name) in list{bytes.push(installed as u8);field(&mut bytes,&name);}
        }
        println!("FONT {}:{}",hex(s.as_bytes()),hex(&bytes));
    }
    for (name,value) in [("font-weight","bolder"),("font-weight","LIGHTER"),("font-weight","normal"),("font-weight","bold"),("font-weight"," 500 "),("font-size","2em"),("font-size"," 2 mm "),("font-size","24pt"),("font-style","oblique"),("opacity","25%"),("stroke-opacity","-1.1 %"),("fill-opacity","50%"),("stop-opacity","0%"),("flood-opacity","NaN%"),("other"," x ")]{
        for parent in [0,99,100,349,350,549,550,749,750,899,900,950]{
            let value_out=values::presentation(name,value,parent);
            println!("VALUE {}:{}:{parent}:{}",hex(name.as_bytes()),hex(value.as_bytes()),hex(value_out.as_bytes()));
            if name!="font-weight" || !matches!(value,"bolder"|"LIGHTER"){break;}
        }
    }
}

#[test]
fn work_exhaustion() {
    // Source order differs from matching order. A partial candidate charge
    // must not consume the remainder on refusal.
    let s = ".a.b.c{x:y}.b{x:b}#x.z{x:1}path{x:2}#x{x:3}.a{v:4;w:5}";
    let mut sheet = css::Sheet::default();
    sheet.parse(s, &mut vec![]).unwrap();
    for start in 0..=21 {
        let mut left = start;
        let result = sheet.matching("path", Some("x"), &["b","a","b","c"], &mut left);
        let rc = match result {
            Err(css::Limit::Work) => 5,
            Ok(_) => 0,
            other => panic!("{other:?}"),
        };
        println!("WORK {}:{start}:{left}:{rc}", hex(s.as_bytes()));
    }
}

#[test]
fn zz_split_whitespace() {
    // Cutting the first scalar mid-sequence makes sniff inspect the
    // valid prefix of the entire input, including a later SVG tag.
    let xml = format!("{}\u{2000}<svg/>", " ".repeat(4095));
    assert!(sniff(xml.as_bytes()));
}

fn message(code: u32, line: u32, tag: &str, key: &str, value: &str, want: &str) {
    println!("MSG {code}:{line}:{}:{}:{}:{}", hex(tag.as_bytes()),
        hex(key.as_bytes()), hex(value.as_bytes()), hex(want.as_bytes()));
}

#[test]
fn diagnostics() {
    use css::Limit::*;
    use exact_svg_file::parse;
    for (i, limit) in [Bytes, Rules, Declarations, Work, Nesting, Applied].iter().enumerate() {
        message(u32::try_from(i).unwrap()+2, 0, "", "", "", &limit.to_string());
    }
    for (code, tag) in [(256,"script"), (257,"animate"), (258,"image"),
                        (259,"foreignObject"), (260,"textPath"), (261,"font"), (262,"unknown")] {
        let doc = parse(&format!("<svg>\n<{tag}/></svg>")).unwrap();
        message(code, 2, tag, "", "", &doc.warnings[0]);
    }
    for (code, key, value) in [(8,"font-family","default"), (9,"bad-key","x"),
            (10,"href","outside"), (11,"fill","???"), (11,"fill",&"丸".repeat(40)),
            (11,"fill",&"丸".repeat(41))] {
        let doc = parse(&format!("<svg><g {key}='{value}'/></svg>")).unwrap();
        message(code, 0, "g", key, value, &doc.warnings[0]);
    }
    let doc = parse("<svg><style>g > path{fill:red}</style></svg>").unwrap();
    message(31, 0, "g > path", "", "", &doc.warnings[0]);
    for (code,tag,source) in [(26,"",String::new()), (27,"g","<g/>".to_string()),
        (29,"",format!("<svg>{}{}</svg>","<g>".repeat(257),"</g>".repeat(257))),
        (30,"",format!("<svg>{}</svg>", "<title/>".repeat(50000)))] {
        let err = parse(&source).unwrap_err();
        message(code, u32::try_from(err.line).unwrap(), tag, "", "", &err.message);
    }
}

#[test]
fn properties() {
    use exact_kernel_style::PropValue;
    use exact_svg_file::{parse, SvgOp};
    for (tag,key,value) in [
        ("text","x","2"),("text","y","3"),("tspan","dx","4"),("tspan","dy","5"),
        ("feOffset","dx","1"),("feOffset","dy","2"),("feMorphology","radius","3"),
        ("feDisplacementMap","scale","1"),("feConvolveMatrix","order","2"),
        ("fePointLight","x","1"),("fePointLight","y","1"),("fePointLight","z","1"),
        ("use","href","#ok"),("g","disabled","true"),("g","disabled","false"),
        ("g","tabIndex","-2"),("g","tabIndex","+17"),("g","scrollTop","-0.125"),
        ("g","id","group"),
    ] {
        let doc = parse(&format!("<svg><{tag} {key}='{value}'/></svg>")).unwrap();
        let (wire,kind,bits) = doc.ops.iter().find_map(|op| {
            let SvgOp::SetProp {id: 2, prop, value: v} = op else { return None };
            let (kind,bits) = match v {
                PropValue::Str(s) => {assert_eq!(&s[..], value); (1, 0)},
                PropValue::Bool(b) => (2, *b as u64),
                PropValue::Int(i) => (3, *i as u64),
                PropValue::Float(f) => (4, f.to_bits()),
            };
            Some((*prop as u16,kind,bits))
        }).unwrap();
        println!("PROP {}:{}:{}:{wire}:{kind}:{bits}",
            hex(tag.as_bytes()),hex(key.as_bytes()),hex(value.as_bytes()));
    }
}

#[test]
fn zz_xml_bounds() {
    // Every interval endpoint of NameStartChar, including both lower
    // endpoints on a line where a generated comparison may hit either.
    for values in [
        &[192,214,216,246,248,767][..],
        &[880,893,895,8191,8204,8205,8304,8591],
        &[11264,12271,12289,55295,63744,64975,65008,65533,65536,983039],
    ] {
        let name: String = values.iter().copied().map(|x|char::from_u32(x).unwrap()).collect();
        tokenize(&format!("<{name}/>")).unwrap();
    }
}

#[test]
fn zzz_selector_and_view_box() {
    for count in [63, 64, 65] {
        let classes: Vec<_> = (0..count).map(|i| format!("c{i}")).collect();
        let style = format!(".{}{{fill:red}}", classes.join("."));
        sheet_case(&style, "rect", "", &classes.join(" "));
    }
    sheet_case("rect.a_b.c-d{fill:red}", "rect", "", "a_b c-d");
    sheet_case("#i_j{fill:red}", "rect", "i_j", "");
    sheet_case("rect.a:b{fill:red}", "rect", "", "a:b");
    sheet_case("#i:j{fill:red}", "rect", "i:j", "");
    natural(b"<svg viewBox='0 0 10 20'/>");
    natural(b"<svg viewBox='0 0 10 20' viewBox='0 0 30 40'/>");
    natural(b"<svg viewBox='bad' viewBox='0 0 30 40'/>");
}

#[test]
fn audited_presentation() {
    for (text, want) in [
        ("<svg><rect opacity='57%'/></svg>", "0.57"),
        ("<svg><text font-size='0px'>x</text></svg>", "0"),
        ("<svg><text font-size='-0px'>x</text></svg>", "-0"),
        ("<svg><text font-size='-1px'>x</text></svg>", "-1px"),
    ] {
        let tokens = exact_svg_file::xml::tokenize(text).unwrap();
        let Event::Start { attrs, .. } = &tokens.events[1] else { panic!("{text}") };
        let (key, raw) = &attrs[0];
        let got = values::presentation(key, raw, 0);
        assert_eq!(got, want, "{text}");
        println!("AUDIT {}:{}", hex(text.as_bytes()), hex(got.as_bytes()));
    }
}
