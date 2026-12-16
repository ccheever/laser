use crate::import::dtcg::{alias, ident, is_token, kind, legacy, segment, target, token_like, Kind};
use serde_json::Value;

fn row(op: u32, raw: &str, name: &str, expected: &[u8]) {
    bytes(op,raw,name.as_bytes(),expected)
}

fn bytes(op: u32, raw: &str, field: &[u8], expected: &[u8]) {
    wire(op,raw.as_bytes(),field,expected)
}

fn wire(op:u32,raw:&[u8],field:&[u8],expected:&[u8]){
    let mut data = op.to_le_bytes().to_vec();
    for bytes in [raw,field,expected] {
        data.extend((bytes.len() as u32).to_le_bytes());
        data.extend(bytes);
    }
    for byte in data { print!("{byte:02x}"); }
    println!();
}

fn document(raw: &str, keys: &[&str]) {
    let root: Value = serde_json::from_str(raw).unwrap();
    for &name in keys {
        let node = target(&root,name);
        row(6,raw,name,&(node.is_some() as u32).to_le_bytes());
        if let Some(node)=node {
            let form = if node.as_object().is_some_and(legacy) { 2u32 } else { is_token(node) as u32 };
            row(3,raw,name,&form.to_le_bytes());
            row(4,raw,name,&(token_like(&root,node) as u32).to_le_bytes());
            let (tag,word)=match alias(node) {
                None => (0u32, String::new()),
                Some(Ok(path)) => (1,path),
                Some(Err(why)) => (2,why),
            };
            let mut answer=tag.to_le_bytes().to_vec();
            answer.extend(word.as_bytes());
            row(5,raw,name,&answer);
        }
    }
}

pub(super) fn harvest() {
    groups();
    kind_inputs();
    resolve_inputs();
    mode_inputs();
    pen_inputs();
    token_inputs();
    document_inputs();
    file_inputs();
    figma_inputs();
    studio_inputs();
    resolver_inputs();
    for raw in ["", "$root", " $root ", "ROOT", "1", "--1-12", "__0", "É9", "9$",
                " 00--s ", "x.2", "Vår blå--gray", "a_\t !7", "  #☃️😅 ", "-.-", "X-! y-Z",
                "a\u{2007}b", "FAMILY", " -\u{a0} ", "U+6", "1A αβ - 9", "a💙-2"] {
        row(0,raw,"",segment(raw).as_bytes());
        row(1,raw,"",ident(raw).as_bytes());
    }
    for raw in ["color","dimension","borderRadius","spacing","sizing","borderWidth","fontSizes",
                "letterSpacing","paragraphSpacing","fontFamily","fontFamilies","fontWeights",
                "fontWeight","number","lineHeights","opacity","duration","cubicBezier",
                "shadow","boxShadow","typography","border","transition","gradient","strokeStyle",
                "boolean","string","","Color","type","duration "," border","numberx","length"] {
        let word=match kind(Some(raw)) {
            Kind::Colour => "color",
            Kind::Other(v) | Kind::Reported(v) => v,
        };
        row(2,raw,"",word.as_bytes());
    }
    document(r##"{"t":{"$value":3},"u":{"type":"color","value":{"x":1}},"group":{"value":{}},"mixed":{"$value":null,"value":1},"old":{"value":1},"a":{"$ref":"#/t"},"b":{"$ref":"{a}"},"c":{"$ref":"#/group"},"d":{"$ref":"#/unknown"},"e":{"$ref":"#/d"},"f":{"$ref":"#/f"},"g":{"$ref":"#/t/$value/x"},"h":{"$ref":"#/t/$value"},"r":{"$ref":"#/a","extra":2}}"##,
             &["#", "{t}", " {u} ", "{group}", "#/group/value", "#/mixed","{old}", "#/a","{b}","{c}","{d}","{e}","{f}","{g}","{h}","{r}","{missing}"," #/t/$value "]);
    document(r##"{"a/b":{"~":{"":{"$value":"#aaa"}}},"a":{"b":["ok",null,2,{"value":false}]},"":{"z":4},"s":"{a.b}","t":" { 2 } ","n":"{a{x}}","e":"{}","d":"{a}}","alias":{"$ref":"#/a~1b/~0//$value"},"v":{"$ref":"#/$value"},"duplicate":1,"duplicate":{"value":"yes"}}"##,
             &["","x","{}","{.z}","#/","{a.b}","{a.b.0}","{a.b.3}","{a.b.3.value}","#//z","#/a/b/0","#/a/b/1","#/a/b/3","#/a/b/4","#/a/b/003","#/a/b/-1","#/a/b/+2","#/a/b/","#/a/b/4294967295","#/a/b/4294967296","#/a/b/56789101112","#/a~1b/~0/","#/a~1b/~0//$value","{s}","{t}","{n}","{e}","{d}","{alias}","{v}","{duplicate}"]);
    document(r##"{"tag~":{},"plain01":0,"bad":{"$ref":7},"other":{"$ref":{}},"odd":{"$ref":"#/plain01"},"esc":{"$ref":"#/tag~"}}"##,
             &["#/tag~","#/plain01","{bad}","{other}","{odd}","{esc}"]);
}
