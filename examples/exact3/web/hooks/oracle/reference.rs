#![allow(dead_code)]
mod events {
    pub mod reach {
        pub struct EdgeMargin;
    }
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
mod emission {
    include!(concat!(env!("RUST_TREE"), "/web/src/control/emission.rs"));
}

fn bytes(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn case(template: &str, pairs: &[(&str, &str)]) {
    let mut packed = vec![];
    for (name, value) in pairs {
        packed.extend((name.len() as u32).to_le_bytes());
        packed.extend((value.len() as u32).to_le_bytes());
        packed.extend(name.as_bytes());
        packed.extend(value.as_bytes());
    }
    let (n, result) = match emission::parts(template, pairs) {
        Ok(text) => (text.len() as i64, text),
        Err(error) => {
            let count = (1..=pairs.len()).find(|&i| emission::parts(template, &pairs[..i]).is_err()).unwrap();
            (-3 - count as i64, error)
        }
    };
    println!("parts\t{}\t{}\t{n}\t{}", bytes(template.as_bytes()), bytes(&packed), bytes(result.as_bytes()));
}
#[cfg(generated)]
mod generated;
#[cfg(generated)]
fn main(){generated::run()}
#[cfg(not(generated))]
fn main() {
    if std::env::args().nth(1).as_deref() == Some("adoption") {
        for mask in [0, 513, 513 | (1<<17), 513 | (1<<29), 513 | (1<<29) | 4096, 0x241e8f8a699] {
            for mode in 0..2 {
                for refused in ["", "tru", "true", "truee", "true\0", "trueπ", "TRUE", "truf",
                                "false", "refused", "verdict!=='Accepted'"] {
                    let mut js = String::new();
                    hot(mask).finish_adoption(&mut js, mode != 0, refused);
                    emit(&format!("control 5 {mask} {mode}"), refused, "", &js);
                }
            }
            for bits in [mask & !4, mask | 4] {
                emit(&format!("control 7 {bits} 0"), "", "", hot(bits).retire());
            }
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("guards") {
        let mut state = 0x241e8f8a699u64;
        for _ in 0..8192 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let mask = state >> 20;
            let h = hot(mask);
            println!("{mask} {} {} {}", h.activates_early() as u8, h.restores_at_startup() as u8,
                     h.event_dispatch().map_or(0, |v| 1 + v as u8));
        }
        return;
    }
    more();
    if option_env!("EXACT_CONTROL_AUDIT").is_some() {return;}
    let tests = include_str!(concat!(env!("RUST_TREE"), "/web/src/control_hooks_tests.rs"));
    let inputs = tests.split_once("for template in [").unwrap().1.split_once(']').unwrap().0;
    for input in inputs.split(", ") {
        case(input.trim_matches('"'), &[("visit", "")]);
    }
    case("", &[]);
    case("/*control.x*/*control.x*/", &[("x", "Y")]);
    case("/*control.a*/", &[("a", "/*control.b*/"), ("b", "ok")]);
    for name in ["visit","", "x\n\t\u{301}\"","🦀"]{
        emit("error",name,"",&parts("",&[(name,"")]).unwrap_err());
    }
    case("/*control.wrong*/", &[("visit", "")]);
    case("x/*control.a*/", &[("a", "/*control.b*/"), ("b", "✓")]);
    case("/*control.a*/", &[("a", ""), ("b", "")]);
    case("/*control.*/", &[("", "123456789012")]);
    let mut seed = 0xabc1u32;
    for len in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        case(&format!("{}/*control.visit*/end", seed), &[("visit", &"Z".repeat(len))]);
    }
}

use emission::{owned, parts, RowHooks};
mod admission { pub fn writer() {} }

include!(concat!(env!("TMPDIR"),"/control.rs"));

fn emit(op: &str, a: &str, b: &str, result: &str) {
    println!("{op}\t{}\t{}\t{}\t{}", bytes(a.as_bytes()), bytes(b.as_bytes()), result.len(), bytes(result.as_bytes()));
}
fn more() {
    for mask in [1, 0x10000020205, 0x0fffdfffffff, 513, 0x24a8300619, 0x3000000, 0x20f60001, 0x20501, 0x401, 0x20503, 0x0c4c1a03, 0x111401, 0x111741, 0x2018002401, 0x1ffffff] {
        let h=hot(mask);
        let audit=if option_env!("EXACT_CONTROL_AUDIT").is_some(){1u64<<46}else{0};
        let flags=mask|audit;
        for mode in 0..2 {
            emit(&format!("control 8 {flags} {mode}"),"","",&h.activation_body(mode!=0).unwrap());
        }
    }
    for mask in [0,1,0x80420001,0x0fffdfffffff, 0x2000001, 0x24a8300619, 0x20f60001, 0x20501, 0x601, 0x440201, 0x428001, 0x0c4c1a03] {
        let mut h=hot(mask);
        let mut flags=mask;
        if option_env!("EXACT_CONTROL_AUDIT").is_some(){flags|=1u64<<46;}
        if h.presses {
            h.gesture_targets="[data-k=n0],[data-k=n42]".into();
            h.gesture_keys="'n0','n42'".into();
            flags|=1<<45;
        }
        for mode in 0..4 {
            emit(&format!("control 9 {flags} {mode}"),&h.gesture_targets,&h.gesture_keys,&h.bootstrap(mode&1!=0,mode&2!=0).unwrap());
        }
    }
    for (i,mask) in [0,1,0x0fffdfffffff,0x2000001,0x24a8300619,0x20f60001,0x20501,0x601,0x440201,0x428001,0x0c4c1a03,0x002406000601,0x002406000601,0x002406000601,0x002006000601,0x008000000101,0x80200401,0x068c01, 0x00200800,0x118601].into_iter().enumerate() {
        let mut h=hot(mask);
        let reader=[0,257,514,3,4,5][i%6];
        use text::Reader::*;
        h.reader=match reader {0=>Some(Single),257=>Some(Multi(1)),514=>Some(Either(2)),3=>Some(Absent),4=>Some(Mixed),_=>None};
        let rows=h.rows("dropPins(node);",true);
        for (part,s) in [rows.attrs.as_str(),&rows.record,&rows.binding,rows.rebind.as_deref().unwrap_or_default(),&rows.listeners,rows.press,rows.click,&rows.retire].iter().enumerate(){
            emit(&format!("rows {mask} {reader} {part}"),"dropPins(node);","",s);
        }
    }
    for s in ["", ".value", ".checked.", ".selectedIndex", "n.value0.a.checked_.checked9.selectedIndexa.valuez.valueZ.valueA.value$.valueé", ".@.Z.0._..checked!.selectedIndex2."] {
        emit("owned",s,"",&owned(s));
    }
    for i in [0,9,10,1000,u32::MAX] {
        emit(&format!("payload {i}"),"x();","",&emission::routed_payload(i,"x();"));
    }
    for (tag,s) in [emission::ROW_PLACEMENT,emission::PAYLOAD,emission::CHECKED,emission::NUMBER,emission::CONTROL].iter().enumerate() {
        emit(&format!("literal {tag}"),"","",s);
    }
    for flags in [0,1,2,3,4,8,16,24,31] {
        let r=emission::RowHooks {
            stable_focus:flags&1!=0,row_input:flags&2!=0,native_views:flags&4!=0,window_items:flags&8!=0,window_rows:flags&16!=0,
            retire:if flags==0 {String::new()} else {"dropPins(node);".into()}, ..Default::default()
        };
        emit("remove",&r.retire,"",&r.remove());
        emit(&format!("runtime {flags}"),&r.retire,"",&r.runtime("in;","click;","inert;").unwrap());
    }
    for s in ["", "\n&<>\"'é", "\r\nx", "line\n", "plain"] {
        let mut html=String::new();
        textarea_markup(&mut html,Some(s));
        emit("control 0 0 0",s,"",&html);
    }
    emit("control 6 0 0","send","fire",&drain_button("send","fire"));
    for mask in [0,1,2,8,10,16,18,19,26,258,267,523,1035,4107,8203,0x7ffff,0x1fefa,0x17008] {
        for mode in [1,2,3] {
            let mut s="page".to_string();
            cold_doors(&mut s,cold(mask),&[0,42],mode&1!=0,mode&2!=0);
            emit(&format!("control 1 {mask} {mode}"),"page","",&s);
        }
        emit(&format!("control 3 {mask} 0"),"","",&cold(mask).activation());
    }
    for mask in [0,1,513,0x7fffffffffff, (1<<27)|513, (1<<28)|513, (1<<15)|513] {
        for mode in 0..8 {
            let mut s=String::new();
            hot(mask).boot_turn(&mut s,mode&1!=0,mode&2!=0,mode&4!=0);
            emit(&format!("control 4 {mask} {mode}"),"","",&s);
        }
        emit(&format!("control 7 {mask} 0"),"","",hot(mask).retire());
    }
}

