use std::{env, fs, fmt::Write};

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn harvest_transforms() {
    let mut vectors = String::new();
    let mut tag = |s: &str| {
        writeln!(vectors, "tag\t{}\t{}", hex(s.as_bytes()), crate::is_module_tag(s)).unwrap();
    };
    for s in include!("inputs.rs") {
        tag(s);
    }
    for s in ["", "a", "a-b", "a-_", "a-0", "a-b_", "a_-z", "z-a09", "a-b-",
        "a-b--c", "a-b/", "a-b:", "a-b`", "a-b{", "a-b@", "a-bé", "a-ß", "a-b\0",
        "remote-surface", "widget-surface", "remote-surfaces", "annotation-xml",
        "color-profile", "font-face", "font-face-src", "font-face-uri", "font-face-format",
        "font-face-name", "missing-glyph", "font-face-format-foo"] {
        tag(s);
    }
    let mut seed = 1243u32;
    for n in 0..64 {
        let mut s = String::from("a-");
        for _ in 0..n%15 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"azqzbiac_9-/0+"[(seed as usize >> 16)%14] as char);
        }
        tag(&s);
    }
    typed(&mut vectors);
    attributes(&mut vectors);
    schema_cases(&mut vectors);
    view_cases(&mut vectors);
    binding_cases(&mut vectors);
    partition_cases(&mut vectors);
    tree_cases(&mut vectors);
    commands(&mut vectors);
    fs::write(env::var("TRANSFORM_VECTORS").unwrap(), vectors).unwrap();
}

include!("typed.rs");
include!("schema_cases.rs");

fn attributes(v:&mut String) {
    use crate::{cx::LowerCx,native::*};
    use contract_syntax::{Attr,Expr};
    let cx=LowerCx::default();
    for tag in ["ghostty-terminal","exact-fixture","text","input"] {
        for name in include!("attr_inputs.rs") {
            if tag=="text" && name!="appearance" || tag=="input" && name!="value"{continue;}
            let span=Default::default();
            let a=Attr{name:name.into(),value:Expr::Ident("v".into(),span),span,written:true};
            let msg=refused(&cx,tag,&a).map(|e|e.message).unwrap_or_default();
            writeln!(v,"attr\t{}\t{}\t{}\t{}",hex(tag.as_bytes()),hex(name.as_bytes()),leftover(tag,&a),hex(msg.as_bytes())).unwrap();
        }
    }
}
include!("trees.rs");
include!("commands.rs");
