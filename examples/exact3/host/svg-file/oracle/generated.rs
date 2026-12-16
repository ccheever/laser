// Compiled as an example alongside an unaltered copy of the stock modules.
// The package library it calls is the K-backed adapter.
use exact_svg_file as port;

fn size_bits((x,y): (f32,f32)) -> (u32,u32) {
    // The Rust optimizer and the host may select different NaN signs and payloads.
    let bits = |v: f32| if v.is_nan() { f32::NAN.to_bits() } else { v.to_bits() };
    (bits(x), bits(y))
}

fn compare(text: &str, raw: &[u8], attrs: &[(String,String)], entity: &str, line: usize) {
    assert_eq!(sniff(raw), port::sniff(raw), "sniff {raw:?}");
    assert_eq!(format!("{:?}", natural(raw)), format!("{:?}", port::natural(raw)), "natural {raw:?}");
    let a = Natural::read(attrs);
    let b = port::Natural::read(attrs);
    assert_eq!(format!("{a:?}"), format!("{b:?}"), "read {attrs:?}");
    assert_eq!(size_bits(a.size()), size_bits(b.size()), "size {attrs:?}");
    assert_eq!(xml::root_tag(text), port::xml::root_tag(text), "root {text:?}");
    assert_eq!(format!("{:?}", xml::decode(entity, line)), format!("{:?}", port::xml::decode(entity, line)), "decode {entity:?}");
    assert_eq!(format!("{:?}", xml::tokenize(text)), format!("{:?}", port::xml::tokenize(text)), "tokens {text:?}");
    let a = parse(text);
    let b = port::parse(text);
    assert_eq!(format!("{a:?}"), format!("{b:?}"), "document {text:?}");
    assert_eq!(a.as_ref().map(Document::islands).map_err(ToString::to_string),
               b.as_ref().map(port::Document::islands).map_err(ToString::to_string), "islands or Display {text:?}");
}

fn main() {
    large_document();
    large_text();
    for doc in ["<svg><rect opacity='57%'/></svg>",
            "<svg><text font-size='0px'>x</text></svg>",
            "<svg><text font-size='-0px'>x</text></svg>",
            "<svg><text font-size='-1px'>x</text></svg>"] {
        compare(doc,doc.as_bytes(),&[],"",1);
    }
    for entity in ["&#1114111;", "&#1114112;", "&#4294967361;", "&#x100000041;"] {
        let text = format!("<svg>{entity}</svg>");
        compare(&text, text.as_bytes(), &[], entity, 1);
    }
    for count in [63, 64, 65] {
        let classes: Vec<_> = (0..count).map(|i| format!("c{i}")).collect();
        let text = format!("<svg><style>.{}{{fill:red}}</style><rect class='{}'/></svg>",
                           classes.join("."), classes.join(" "));
        compare(&text, text.as_bytes(), &[], "", 1);
    }
    for text in [
        "<svg><style>rect.a_b.c-d{fill:red}</style><rect class='a_b c-d'/></svg>",
        "<svg><style>#i_j{fill:red}</style><rect id='i_j'/></svg>",
        "<svg viewBox='0 0 10 20' viewBox='0 0 30 40'/>",
    ] {
        compare(text, text.as_bytes(), &[("viewBox".into(),"0 0 10 20".into()),
                                         ("viewBox".into(),"0 0 30 40".into())], "", 1);
    }
    for x in [0.0, -0.0, f32::NAN, f32::INFINITY, f32::from_bits(1)] {
        let view_box = Some([0.0, 0.0, x, 0.0]);
        let a = Natural {width: Some(x), height: None, view_box};
        let b = port::Natural {width: Some(x), height: None, view_box};
        assert_eq!(size_bits(a.size()),size_bits(b.size()),"constructed Natural {a:?}");
    }
    let mut state = 0x7baf_a901_16d1_e308u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    macro_rules! pick {
        ($($v:expr),+ $(,)?) => {{
            let array = [$($v),+];
            array[next() % array.len()]
        }}
    }
    let mut count = 0;
    for i in 0..1_000_000 {
        let n = next() % 99991;
        let width = format!("{}{}{}",pick!("","-",".","+","  "),n,pick!("","px","%","Q","pt","cm","rem","e2","mm","em","pc","in","e-3","?"));
        let rect = format!("0, {} {} {}",pick!("bad","1","0","-3"),next()%11,n);
        let attrs = [("width".to_owned(),width.clone()),("viewBox".to_owned(),rect.clone())];
        let entity = format!("{}{}&#{};{}", pick!("","\n","é","\0","&lt;"),pick!("&amp;","&apos;","&bad;","&#x41;","&",""),next()%0x120000,i);
        let prolog = pick!(""," \n","\u{feff}","<?x?>","<!--\n-->","<!DOCTYPE svg>");
        let tag = pick!("g","rect","path","mask","filter","title","text","svg:g","switch","foo","script","tspan","svg:style","metadata");
        let body = match next()%24 {
            0 => format!("<style>.c{{opacity:{}%;}}</style><{tag} class='c'/>",n%100),
            1 => format!("<{tag} style='font-weight:bolder'/>"),
            2 => format!("<text font-family='Gill Sans, serif'>{n}</text>"),
            3 => format!("<{tag}><!-- -->{entity}</{tag}>"),
            4 => format!("<{tag}><![CDATA[\n{n}]]></{tag}>"),
            5 => format!("<{tag} x='{}'/>",entity),
            6 => format!("<{tag} requiredFeatures='x'><{tag}/></{tag}>"),
            7 => format!("<{tag}/>\n</wrong>"),
            8 => format!("<{tag} a={n}>"),
            9 => format!("<{tag} {n}/>"),
            10 => format!("<{tag}>"),
            11 => format!("<{tag} attr='{}'/>",char::from_u32((n%128) as u32).unwrap()),
            12 => format!("<g><{tag}/></g>"),
            13 => format!("<{tag} a='unclosed"),
            14 => format!("<{tag} id='n{n}'/>"),
            15 => format!("<{tag}>&#x{n:x};</{tag}>"),
            16 => "<![CDATA[".to_owned(),
            17 => "<!--".to_owned(),
            18 => "<!DOCTYPE svg [".to_owned(),
            19 => String::new(),
            _ => format!("<{tag}/>"),
        };
        let mut text = match next()%5 {
            0 => format!("{prolog}<svg width='{width}' viewBox='{rect}'>{body}</svg>"),
            1 => format!("{prolog}<svg:svg width='{width}'>{body}</svg:svg>"),
            2 => format!("{prolog}<{tag} width='{width}'>{body}</{tag}>"),
            _ => format!("{prolog}<svg><!--{i}-->{body}</svg>"),
        };
        if i < 256 {
            text = format!("<svg><{} a='{n}'/></svg>",char::from(i as u8));
        } else if i < 260 {
            let depth = MAX_DEPTH+i-258;
            text = format!("<svg>{}{}</svg>","<g>".repeat(depth),"</g>".repeat(depth));
        } else if i < 264 {
            text = format!("{}<svg/>"," ".repeat(4096+i-262));
        } else if i < 267 {
            text = format!("<svg><style>{}</style></svg>"," ".repeat(1048576+i-265));
        } else if i == 267 {
            text.clear();
        }
        let mut raw = text.as_bytes().to_vec();
        if i < 256 {
            raw[6]=i as u8;
        } else if !raw.is_empty() && next()%8==0 {
            let p = next()%raw.len();
            raw[p] = next() as u8;
        }
        compare(&text, &raw, &attrs, &entity, i+1);
        count += 1;
    }
    println!("compared {count}");
}
