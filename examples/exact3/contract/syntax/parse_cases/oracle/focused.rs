use contract_syntax::{parse, parse_source, Expr, Lexer, Node, Span};
use std::io::Write;

fn word(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}

fn bytes(out: &mut Vec<u8>, value: &[u8]) {
    word(out, value.len().try_into().unwrap());
    out.extend(value);
}

fn span(out: &mut Vec<u8>, s: Span) {
    for w in [s.line, s.col, s.end_col, s.source_id] {
        word(out, w);
    }
}

// Wire ordinals in shared.lsrk. Keep the match exhaustive.
fn kind(e: &Expr) -> u32 {
    match e {
        Expr::Number(..) => 0,
        Expr::Str(..) => 1,
        Expr::Template(..) => 2,
        Expr::Bool(..) => 3,
        Expr::None(..) => 4,
        Expr::List(..) => 5,
        Expr::Some(..) => 6,
        Expr::Ident(..) => 7,
        Expr::Member(..) => 8,
        Expr::RecordUpdate { .. } => 9,
        Expr::Call(..) => 10,
        Expr::NamedArg(..) => 11,
        Expr::Unary(..) => 12,
        Expr::Binary(..) => 13,
        Expr::Ternary(..) => 14,
        Expr::Match { .. } => 15,
        Expr::ParseId { .. } => 16,
        Expr::EnumVariant { .. } => 17,
        Expr::EnumMatch { .. } => 18,
        Expr::Hole(..) => 19,
        Expr::OutcomeIs { .. } => 20,
        Expr::Arrow { .. } => 21,
        Expr::Let { .. } | Expr::Typed { .. } => panic!("compiler-generated expression"),
    }
}

fn emit(prefix: &str, index: usize, data: &[u8]) {
    let mut out = std::io::stdout().lock();
    writeln!(out, "pub fn test_cs_cases_{prefix}_{index}() -> bool:").unwrap();
    write!(out, "  return cs_cases_{prefix}(b\"").unwrap();
    for byte in data {
        write!(out, "\\x{byte:02x}").unwrap();
    }
    writeln!(out, "\")").unwrap();
}

fn main() {
    let data = std::fs::read("focus.bin").unwrap();
    let mut input = data.as_slice();
    let mut collections = 0;
    let mut expressions = 0;
    while !input.is_empty() {
        let mut next = || u32::from_le_bytes(input.split_off(..4).unwrap().try_into().unwrap());
        let op = next();
        let len = next();
        let id = next();
        let src = std::str::from_utf8(input.split_off(..len as usize).unwrap()).unwrap();
        if op == 0 {
            let mut data = vec![];
            bytes(&mut data, src.as_bytes());
            match parse(src) {
                Err(e) => {
                    word(&mut data, 1);
                    span(&mut data, e.span);
                    bytes(&mut data, format!("{}|{}", e.id, e.message).as_bytes());
                }
                Ok(file) => {
                    let c = &file.collections()[0];
                    word(&mut data, 0);
                    span(&mut data, c.origin_span);
                    word(&mut data, u32::from(c.descending));
                    bytes(&mut data, c.order.as_bytes());
                    bytes(&mut data, &c.forms().iter().map(|f| *f as u8).collect::<Vec<_>>());
                    word(&mut data, c.field_paths.len().try_into().unwrap());
                    for path in &c.field_paths {
                        span(&mut data, path.field_span);
                        span(&mut data, path.pointer_span);
                    }
                }
            }
            emit("collection",collections,&data);
            collections += 1;
        } else {
            let file = parse_source(src,id).unwrap();
            let tokens = Lexer::tokenize_at(src,Span::at(1,1,1,id)).unwrap();
            let mut roots: Vec<_> = file.fns.iter().map(|f| (&f.body,false)).collect();
            for component in &file.components {
                if let Node::Element {attrs,..} = &component.view[0] {
                    roots.extend(attrs.iter().map(|a| (&a.value,true)));
                }
                roots.extend(component.provides.iter().map(|p| (&p.expr,false)));
            }
            for (root,attribute) in roots {
                let mut data = vec![];
                let (first,last) = file.names.expression(root).unwrap();
                let start = tokens.iter().position(|t| t.span == first).unwrap();
                let end = tokens.iter().position(|t| t.span == last).unwrap()+1;
                word(&mut data, id);
                word(&mut data, start.try_into().unwrap());
                word(&mut data, end.try_into().unwrap());
                bytes(&mut data, src.as_bytes());
                word(&mut data,u32::from(attribute));
                let bits = if let Expr::Number(n,_) = root { n.to_bits() } else { 0 };
                data.extend(bits.to_le_bytes());
                for e in root.walk() {
                    let (a,b) = file.names.expression(e).unwrap();
                    word(&mut data,kind(e));
                    span(&mut data,a);
                    span(&mut data,b);
                }
                emit("extent",expressions,&data);
                expressions += 1;
            }
        }
    }
}
