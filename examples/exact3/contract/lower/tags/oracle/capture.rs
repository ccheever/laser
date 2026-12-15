#![allow(dead_code)]
use contract_lower::tags::{self, AttrTarget as A};
#[cfg(not(tag_generate))]
use contract_lower::tags::PropTy;
use contract_syntax::{Attr, Expr, Span};
#[cfg(not(tag_generate))]
use exact_kernel_style::{ARIA_ROLES, PropId};
mod error;
use error::{LowerError, err};
mod states {
    pub use contract_lower::PRESS_OPACITY_TO;
}
mod roles;
mod spelling;
mod values {
    use contract_syntax::{Expr, UnOp};
    include!("numbers.rs");
}
mod private {
    use contract_lower::tags::{Tag, tag};
    use exact_kernel_style::StyleId;
    include!("private.rs");
    #[cfg(tag_generate)]
    include!("link_color.rs");
}
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn target(x: Option<A>) -> Vec<u8> {
    match x {
        Some(A::Styles(ids)) => [vec![0], ids.iter().map(|i| *i as u8).collect()].concat(),
        Some(A::Prop(id)) => [vec![1], (id as u16).to_le_bytes().to_vec()].concat(),
        Some(A::InvertedBoolProp(id)) => [vec![2], (id as u16).to_le_bytes().to_vec()].concat(),
        Some(A::Handler(name)) => [&[3u8][..], name.as_bytes()].concat(),
        Some(A::Flex) => vec![4],
        Some(A::Shorthand) => vec![5],
        Some(A::Surface) => vec![6],
        Some(A::MediaMetadata) => vec![7],
        Some(A::DataTransfer) => vec![8],
        None => vec![],
    }
}
fn tag(name: &str) -> Vec<u8> {
    let Some(t) = tags::tag(name) else {
        return vec![];
    };
    let mut b = vec![t.node_type as u8];
    b.extend(
        t.positional
            .map(|p| p as u16)
            .unwrap_or(u16::MAX)
            .to_le_bytes(),
    );
    b.extend([t.fixed_styles.len() as u8, t.fixed_props.len() as u8]);
    for &(id, s) in t.fixed_styles {
        b.extend([id as u8, s.len() as u8]);
        b.extend(s.as_bytes());
    }
    for &(id, s) in t.fixed_props {
        b.extend((id as u16).to_le_bytes());
        b.push(s.len() as u8);
        b.extend(s.as_bytes());
    }
    b
}
fn answer(kind: &str, k: &str) -> Vec<u8> {
    match kind {
        "tag" => tag(k),
        "attr" => target(tags::attr(k)),
        "rename" => tags::renamed(k).unwrap_or_default().as_bytes().to_vec(),
        "html" => private::html_tag(k).unwrap_or_default().as_bytes().to_vec(),
        _ => unreachable!(),
    }
}
fn emit(kind: &str, name: &str) {
    let b = answer(kind, name);
    println!("{kind}\t{}\t{}", hex(name.as_bytes()), hex(&b));
}
fn valued(name: &str, kind: u8, text: &str) {
    let at = Span::default();
    let lit = || Expr::Str(text.into(), at);
    let id = || Expr::Ident("x".into(), at);
    let value = match kind {
        0 => Expr::None(at),
        1 => lit(),
        2 => id(),
        3 => Expr::Call("f".into(), vec![], at),
        4 => Expr::Ternary(
            Box::new(id()),
            Box::new(lit()),
            Box::new(Expr::Str("none".into(), at)),
            at,
        ),
        5 => Expr::Ternary(Box::new(id()), Box::new(lit()), Box::new(id()), at),
        6 => Expr::Bool(false, at),
        _ => unreachable!(),
    };
    let t = target(tags::attr_valued(name, &value));
    let a = Attr {
        name: name.into(),
        value,
        span: at,
        written: true,
    };
    let rows: Vec<_> = tags::rows(&a).into_iter().map(|r| r as u8).collect();
    println!(
        "valued\t{}\t{kind}\t{}\t{}\t{}",
        hex(name.as_bytes()),
        hex(text.as_bytes()),
        hex(&t),
        hex(&rows)
    );
}
use contract_lower::tags::Tag;
mod attrs;
include!("validators.rs");
include!("trees.rs");
#[cfg(tag_generate)]
mod generate;
#[cfg(tag_generate)]
include!("bindings.rs");
#[cfg(tag_generate)]
fn main() {
    generate::run();
}
#[cfg(not(tag_generate))]
fn main() {
    trees();
    for kind in ["tag","attr","rename"] {
        for key in ["feMorpholo","divi","rowheader","mar","form"] {
            emit(kind,key);
        }
    }
    validators();
    let mut seed = 0x5eed_1081u32;
    for line in include_str!("keys.tsv").lines() {
        let (kind, key) = line.split_once('\t').unwrap();
        assert_eq!(
            answer(kind, key).is_empty(),
            kind == "rename" && matches!(key, "className" | "class" | "style"),
            "{kind} {key}"
        );
        emit(kind, key);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if seed % 8 == 0 {
            let mut k = key.to_string();
            k.insert(seed as usize % key.len(), 'x');
            emit(kind, &k);
        }
    }
    for kind in ["tag", "attr", "rename", "html"] {
        for name in ["", "é", "none", "input\0", "unknown", "FontSize", "class"] {
            emit(kind, name);
        }
    }
    for p in PropId::ALL {
        let t = match tags::prop_ty(p) {
            PropTy::Str => 0,
            PropTy::Bool => 1,
            PropTy::Int => 2,
            PropTy::Float => 3,
        };
        println!("prop\t{}\t{t}", p as u16);
        if p.image_hint().is_some() {
            emit("attr", p.name());
        }
    }
    for &(name, _, _) in contract_lower::style_names::STYLE_NAMES {
        emit("attr", name);
        valued(name, 0, "");
    }
    for (i, key) in tags::HEAD_FIELDS.iter().enumerate() {
        println!("head\t{i}\t{}", hex(key.as_bytes()));
    }
    for st in [
        "active",
        "hover",
        "focus-visible",
        "disabled",
        "checked",
        ":active",
        "unknown",
    ] {
        for row in [
            "background-color",
            "color",
            "cursor",
            "opacity",
            "scale",
            "width",
            "id",
            "grid",
            "",
            ":active color",
        ] {
            let k = format!(":{st} {row}");
            emit("attr", &k);
            println!("style\t{}\t{}", hex(k.as_bytes()), tags::style(&k));
        }
    }
    for name in [
        "outline",
        "resize",
        "list-style",
        "list-style-type",
        "listStyle",
        "press",
        "id",
        "xxx",
        "width",
        "flex",
        "color",
        "border",
    ] {
        for kind in 0..=6 {
            for text in ["none", "red", " NONE\n", "\u{2003}None\u{a0}", ""] {
                if kind == 1 || kind == 4 || kind == 5 || text == "none" {
                    valued(name, kind, text);
                }
            }
        }
    }
    for name in [
        "column", "row", "text", "p", "P", "view", "button", "image", "",
    ] {
        println!(
            "para\t{}\t{}",
            hex(name.as_bytes()),
            private::paragraph(name)
        );
    }
    for name in [
        "id",
        "x",
        "",
        "aaa",
        "buton",
        "roow",
        "feMerg",
        "viewx",
        "veiw",
        "collumn",
        "idth",
        "widt",
        "widthh",
        "wdith",
        "width",
        "hight",
        "alertPar",
        "-exact-press-opacity-t",
        "colo",
        "coloR",
        "colôr",
        "displayy",
        "dislpay",
        "boder",
        "for",
        "backgound-color",
        "clss",
        "hrefx",
        "hrfe",
        "onpres",
        "cheked",
        "x-zz",
        "unknown",
        "aria-labelx",
    ] {
        for (i, x) in [
            spelling::similar_tag(name),
            spelling::similar_attr(name, false),
            spelling::similar_attr(name, true),
        ]
        .iter()
        .enumerate()
        {
            println!(
                "spell\t{i}\t{}\t{}",
                hex(name.as_bytes()),
                hex(x.as_deref().unwrap_or("").as_bytes())
            );
        }
    }
    for &word in ARIA_ROLES.iter().chain(
        [
            "",
            " ",
            "\u{2003}",
            "buton",
            "BUTTON",
            "button range",
            "foo widget",
            "x Select",
            "INPUT foo",
            "buttonx chekbox",
            "BUtTonX",
            "none",
            "window",
            "\tbad\nlist",
            "ä\u{a0}bad",
            "button\u{b}menu",
            "buton buton",
            "radioo buton",
            "widget range",
            "command",
            "composite",
            "input",
            "landmark",
            "range",
            "roletype",
            "section",
            "sectionhead",
            "select",
            "structure",
            "widget",
        ]
        .iter(),
    ) {
        let r = roles::check(&Expr::Str(word.into(), Span::default()));
        let msg = r
            .err()
            .map(|e| {
                assert_eq!(e.id, "lower-unknown-role");
                e.message
            })
            .unwrap_or_default();
        println!("role\t{}\t{}", hex(word.as_bytes()), hex(msg.as_bytes()));
    }
}
