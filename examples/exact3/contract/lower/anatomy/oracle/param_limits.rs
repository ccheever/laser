use contract_lower::{params, LowerError};
use contract_syntax::{File, Span};
use exact_forma::{At, Design, Token};
#[allow(dead_code)]
#[path = "abi/anatomy.rs"]
mod cl_ffi;

mod candidate {
    use super::*;
    include!("param_lines.rs");
}

fn main() {
    let mut file = contract_syntax::parse("component Card:\n  view\n    text \"Card\"\n").unwrap();
    let identity = "lib/card.contract#Card";
    file.components[0].params.identity = Some(identity.into());
    let param = params::ParamToken {
        token: "param.f123.Card.gap".into(),
        full: format!("{identity}.gap"),
        identity: identity.into(),
        param: contract_syntax::params::ComponentParam {
            name: "gap".into(),
            kind: "length".into(),
            default: "space.md".into(),
            default_span: Span::default(),
            span: Span::default(),
            attrs: vec![],
        },
        package: Some("lib".into()),
        root: None,
    };
    let params = std::slice::from_ref(&param);
    let at = |value: &str| At { value: value.to_owned(), line: 3, col: 8 };
    let mut design = Design::default();
    design.params.push(Token {
        name: at(""), value: at("4px"), kind: None, whens: vec![], meta: vec![],
    });
    let mut seed = 0x1139_0008u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut bytes = match next()%9 {
            0 => b"Card.gap".to_vec(),
            1 => param.full.as_bytes().to_owned(),
            2 => b"lib/".to_vec(),
            3 => b"Card.".to_vec(),
            4 => "é/".as_bytes().to_vec(),
            5 => b"lib2/".to_vec(),
            6 => b"lib/card.contract#Card.".to_vec(),
            _ => vec![],
        };
        if i<256 {
            bytes.push(i as u8);
        } else if i==256 {
            bytes.resize(u16::MAX as usize,b'a');
        } else if next()%3 != 0 {
            let alphabet = b"#/.Cardgplibe\n\0";
            for _ in 0..next()%32 {
                bytes.push(alphabet[next() as usize%alphabet.len()]);
            }
        }
        let Ok(s) = std::str::from_utf8(&bytes) else {
            assert_eq!(cl_ffi::cl_anatomy_param_diagnostic(&[],&bytes,&[],&[],
                &mut [0;256],&mut [0;256]),Ok(u64::from(u32::MAX)), "{i} {bytes:?}");
            count+=1;
            continue;
        };
        design.params[0].name.value = s.into();
        file.library_packages = match next()%3 {
            0 => vec!["lib".into()],
            1 => vec!["é".into(),"lib".into()],
            _ => vec![],
        };
        file.library.clear();
        if next()%2==0 { file.library.push(identity.into()); }
        let mut ids = params::identities(&file);
        if next()%2==0 { ids.push("other#Card".into()); }
        let want = param_lines(&design, params, &ids, &file);
        let got = candidate::param_lines(&design, params, &ids, &file);
        let result = |v: Vec<(u32,u32,LowerError)>| v.into_iter()
            .map(|(line,col,e)| (line,col,e.id,e.message,e.span)).collect::<Vec<_>>();
        assert_eq!(result(got),result(want),"{i} {s:?} {:?} {:?} {ids:?}",file.library_packages,file.library);
        count+=1;
    }
    println!("{count} {}", check_hosts());
}
