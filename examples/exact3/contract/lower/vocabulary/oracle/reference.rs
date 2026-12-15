use contract_lower::{dataset, editor_grammar as grammar, vocab as v, part_colors as pc};
use exact_kernel_style::{StyleId, PropId};
use std::fmt::Write;

fn hex(data: &[u8]) -> String {
    let mut s=String::new();
    for byte in data {write!(s,"{byte:02x}").unwrap();}
    s
}
fn emit(kind: &str, input: &str, val: Option<&str>) {
    let result = val.map(|s| if s.is_empty() { "=".to_owned() } else {hex(s.as_bytes())}).unwrap_or_else(||"-".into());
    println!("{kind}\t{}\t{result}",hex(input.as_bytes()));
}
fn list<'a>(items: impl IntoIterator<Item=&'a str>) -> String {
    let mut s=String::new();
    for item in items {s.push_str(item);s.push('\0');}
    s
}
use std::env;
use std::fs;

fn main() {
    let src = fs::read_to_string(env::var("RUST_TREE").unwrap() + "/contract/lower/src/dataset.rs").unwrap();
    let tests = src.split("fn words_are_lowercase_html_data_names()").nth(1).unwrap().split("fn gesture_attr_").next().unwrap();
    let mut words: Vec<String> = tests.split(" in [").skip(1).flat_map(|row| {
        row.split(']').next().unwrap().split('"').skip(1).step_by(2).map(String::from)
    }).collect();
    assert_eq!(words.len(), 33);
    words.extend(["a","z","a0","z9","aa:","a/","a-1","a-0","a-é","{","@","a0-b2","a-z","a_","a--","0","9"].map(String::from));
    let mut seed: u32 = 1086;
    for i in 0..64 {
        let mut word = String::new();
        for _ in 0..i%15 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            word.push(b"abzc-09-A!"[(seed >> 8) as usize % 10] as char);
        }
        words.push(word);
    }
    for w in &words {
        emit("word",w,Some(if dataset::is_word(w) {"1"} else {"0"}));
        emit("reserved",w,Some(if dataset::reserved(w) {"1"} else {"0"}));
    }
    for word in src.split("const HOST_WORDS:").nth(1).unwrap().split("];").next().unwrap().split('"').skip(1).step_by(2) {
        emit("reserved",word,Some(if dataset::reserved(word) {"1"} else {"0"}));
    }
    for name in ["", "data", "data-", "Data-foo", "data-a2-b","data-é", "data-data-", "symbol", "symbol-z","bitmap","bitmaps","exact-"] {
        emit("prefix",name,dataset::word(name));
        emit("reserved",name,Some(if dataset::reserved(name) {"1"} else {"0"}));
    }
    for (key,items) in [
        ("background-color", &["", "#0", "#badbad", "#ABC099ff", "#1234567", "#aaaaag", "1234567", "#00aaffff0"][..]),
        ("height", &["1", "0", "000", "65535px", "65536px","px","-1px","2.0", "5PX","4pxpx"]),
        ("width", &["9px", "1 "]), ("border-width",&["3","9.9"]), ("border-radius",&["4px","-5"]),
        ("backdrop-filter",&["","blur()","blur(px)","blur(.px)","blur(.5px)","blur(1.px)","blur(00.0px)","blur(0..1px)","blur(64px)","blur(64.000003814697265625px)","blur(64.000003814697265626px)","blur(65px)","blur(64.00001px)","blur(640px)", "blur(+1px)", "blur(3em)"]),
        ("x",&["0"]),
    ] {
        for value in items {
            emit("part",&format!("{key}\0{value}"),Some(if dataset::part_value(key,value) {"1"} else {"0"}));
        }
    }
    for value in ["box-shadow 110ms ease","all 1s","width 1s","box-shadow 1s, opacity 1s","box-shadow 1s; color:red","box-shadow 1s\n",
                  "none","box-shadow 1s spring(1,2,3)","box-shadow 1s linear","box-shadow 1s cubic-bezier(.5,0,.5,1)","box-shadow 1s\u{7f}"] {
        emit("motion",value,Some(if dataset::part_value("transition",value) {"1"} else {"0"}));
    }
    for g in src.split("fn gesture_attr_lowers_to_").nth(1).unwrap().split("gesture=\"").skip(1)
            .map(|g|g.split('"').next().unwrap()).chain(["","tap()","detents(translate, 1, 0)", "pan(", "tap())","unknown()",
                "swipe(sideways)","tap(); sequence(0, 0)","tap(); pan(); require-failure(0,1); require-failure(1,0)"]) {
        let msg=exact_motion::gesture::parse_gesture_dsl(g).err().map(|e|e.to_string()).unwrap_or_default();
        emit("gesture",g,Some(&msg));
    }
    for s in ["","none","none ","0 0 red","red 0 0","blue inset 0 0","1px 2px -3px red","1px 2px 3px -1px red",
              "1px 2px","0 0 unknown","0 0 red,0 0 blue","red 1px", "red 0 inset 0", "0 0 red,0 0 red,0 0 red,0 0 red,0 0 red,0 0 red,0 0 red,0 0 red,0 0 red"] {
        emit("shadow",s,Some(if dataset::part_value("box-shadow",s) {"1"} else {"0"}));
    }
    for (i,&(decl,key,prop)) in pc::COLORS.iter().enumerate() {
        emit("decl",decl,Some(&i.to_string()));
        emit("property",key,pc::property(key).map(|p| {assert_eq!(p,prop);p}));
    }
    emit("decl","::selection other",None);
    emit("property","wrong",pc::property("wrong"));
    for property in ["color","background-color","scrollbar-color",""] {
        for value in ["","auto"," auto  ","\u{2002}auto\u{a0}","AUTO","red","red blue","  red  blue  ","a b c","a\tb","a\u{b}b","a\nb","a\rb","a\u{c}b","a\u{a0}b","a\u{2003} \u{a0}b","rgb(1 2 3) var(x y)","( () ) x",") ( x","( x y", "a (b c", "a b )", "☀️ 🌎", "a a", "auto red"] {
            let result=match pc::components(property,value) {
                Ok(parts)=>list(parts),
                Err(msg)=>format!("!{msg}"),
            };
            emit("colors",&format!("{property}\0{value}"),Some(&result));
        }
    }
    for (i,rows) in [v::TAG_CANDIDATES,v::ATTR_CANDIDATES,v::RENAMED_CANDIDATES,v::HTML_CANDIDATES,grammar::KEYWORDS].iter().enumerate() {
        emit("raw",&i.to_string(),Some(&list(rows.iter().copied())));
    }
    emit("tags","",Some(&list(v::tags().into_iter().map(|x|x.0))));
    emit("attrs","",Some(&list(v::attrs().into_iter().map(|x|x.0))));
    emit("renamed","",Some(&list(v::renamed().into_iter().map(|x|x.0))));
    emit("html_tags","",Some(&list(v::html_tags().into_iter().map(|x|x.0))));
    emit("textmate","",Some(&grammar::generate_textmate_grammar().to_string()));
    emit("treesitter","",Some(&grammar::generate_treesitter_grammar()));
    for (i,a) in v::COMPILE_ATTRS.iter().enumerate() {
        emit("compile",a.name,Some(&i.to_string()));
        for (k,field) in [a.name,a.accepts,a.only,a.note].iter().enumerate() {
            emit("field",&format!("{i},{k}"),Some(field));
        }
    }
    emit("compile","Class",None);
    for name in v::TAG_NOTES.iter().map(|p|p.0).chain(["", "unknown"]) {
        emit("note",name,v::tag_note(name));
    }
    for name in ["wakelock","orientationlock","", "reachstart","reachend","é"] {
        emit("screen",name,v::screen_lock_note(name));
        emit("edge",name,Some(&v::collection_edge_refusal(name)));
    }
    for p in [PropId::LiftInset,PropId::LiftBackground,PropId::DropAccept,PropId::DropReject,PropId::NavigationDetent,PropId::Target,PropId::ParagraphDirs,PropId::Dataset] {
        emit("accept",&(p as u16).to_string(),v::accepts(p));
    }
    for row in StyleId::ALL {
        let key=row.bit().to_string();
        emit("default",&key,v::default(row));
        emit("codec",&key,Some(&v::codec(row)));
        emit("role",&key,Some(if v::takes_roles(row) {"1"} else {"0"}));
        emit("authored",&key,Some(&list(v::authored_names(row))));
        let entries=v::style_hosts(row);
        for (i,e) in entries.iter().enumerate() {
            emit("host",&format!("{key},{i}"),Some(&format!("{}\0{}\0{}{}",e.host,e.on.unwrap_or(""),e.none as u8 as char,e.why)));
        }
        emit("host",&format!("{key},{}",entries.len()),None);
    }
    emit("transitions","",Some(&list(v::transition_properties())));
    let (exact,css)=v::color_roles();
    emit("roles","false",Some(&list(exact)));
    emit("roles","true",Some(&list(css)));
    for w in ["large","fit-content","medium","0","-1","12","100.1%","1%","100%","0%","nan","inf","", "auto"] {
        emit("detent",w,Some(if v::detent_word(w) {"1"} else {"0"}));
    }
}
