use contract_syntax::ast::{Expr, FnDecl, TemplatePart, TypeExpr, BinOp, UnOp};
use contract_syntax::parser::parse_source_all;
use contract_syntax::Span;
use std::fmt::Write;

fn esc(s: &str) -> String { let mut o = String::new(); for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\t' => o.push_str("\\t"), c => o.push(c) } } o }
fn sp(s: &Span) -> String { format!("\"line\":{},\"col\":{},\"end_col\":{}", s.line, s.col, s.end_col) }
fn binop(op: &BinOp) -> &'static str { match op { BinOp::Add=>"+",BinOp::Sub=>"-",BinOp::Mul=>"*",BinOp::Div=>"/",BinOp::Rem=>"%",BinOp::Eq=>"==",BinOp::Ne=>"!=",BinOp::Lt=>"<",BinOp::Le=>"<=",BinOp::Gt=>">",BinOp::Ge=>">=",BinOp::And=>"&&",BinOp::Or=>"||" } }
fn ty(t: &TypeExpr) -> String { match t { TypeExpr::Named(n, _) => format!("\"{}\"", esc(n)), TypeExpr::Option(i, _) => format!("{{\"option\":{}}}", ty(i)), TypeExpr::List(i, _) => format!("{{\"list\":{}}}", ty(i)), TypeExpr::Enum(vs, _) => format!("{{\"enum\":[{}]}}", vs.iter().map(|v| format!("\"{}\"", esc(v))).collect::<Vec<_>>().join(",")) } }

struct Binder { name: String, span: Span }
fn node(e: &Expr, scope: &mut Vec<Binder>, resolve: &mut Vec<String>) -> String {
    match e {
        Expr::Number(n, s) => format!("{{\"k\":\"number\",\"v\":{},{}}}", n, sp(s)),
        Expr::Str(v, s) => format!("{{\"k\":\"str\",\"v\":\"{}\",{}}}", esc(v), sp(s)),
        Expr::Bool(b, s) => format!("{{\"k\":\"bool\",\"v\":{},{}}}", b, sp(s)),
        Expr::None(s) => format!("{{\"k\":\"none\",{}}}", sp(s)),
        Expr::Some(i, s) => format!("{{\"k\":\"some\",\"e\":{},{}}}", node(i, scope, resolve), sp(s)),
        Expr::List(items, s) => format!("{{\"k\":\"list\",\"items\":[{}],{}}}", items.iter().map(|i| node(i, scope, resolve)).collect::<Vec<_>>().join(","), sp(s)),
        Expr::Ident(name, s) => {
            let to = scope.iter().rev().find(|b| &b.name == name).map(|b| format!("{{{}}}", sp(&b.span))).unwrap_or_else(|| "\"free\"".into());
            resolve.push(format!("{{\"name\":\"{}\",{},\"to\":{}}}", esc(name), sp(s), to));
            format!("{{\"k\":\"ident\",\"name\":\"{}\",{}}}", esc(name), sp(s))
        }
        Expr::Member(obj, field, s) => format!("{{\"k\":\"member\",\"obj\":{},\"field\":\"{}\",{}}}", node(obj, scope, resolve), esc(field), sp(s)),
        Expr::Call(name, args, s) => format!("{{\"k\":\"call\",\"name\":\"{}\",\"args\":[{}],{}}}", esc(name), args.iter().map(|a| node(a, scope, resolve)).collect::<Vec<_>>().join(","), sp(s)),
        Expr::NamedArg(name, v, s) => format!("{{\"k\":\"named\",\"name\":\"{}\",\"e\":{},{}}}", esc(name), node(v, scope, resolve), sp(s)),
        Expr::Unary(op, i, s) => format!("{{\"k\":\"unary\",\"op\":\"{}\",\"e\":{},{}}}", match op { UnOp::Neg => "-", UnOp::Not => "!" }, node(i, scope, resolve), sp(s)),
        Expr::Binary(op, l, r, s) => format!("{{\"k\":\"binary\",\"op\":\"{}\",\"l\":{},\"r\":{},{}}}", binop(op), node(l, scope, resolve), node(r, scope, resolve), sp(s)),
        Expr::Ternary(c, a, b, s) => format!("{{\"k\":\"ternary\",\"c\":{},\"a\":{},\"b\":{},{}}}", node(c, scope, resolve), node(a, scope, resolve), node(b, scope, resolve), sp(s)),
        Expr::Match { subject, var, some, none, span } => {
            let subj = node(subject, scope, resolve);
            scope.push(Binder { name: var.clone(), span: *span });
            let so = node(some, scope, resolve);
            scope.pop();
            let no = node(none, scope, resolve);
            format!("{{\"k\":\"match\",\"subject\":{},\"var\":\"{}\",\"some\":{},\"none\":{},{}}}", subj, esc(var), so, no, sp(span))
        }
        Expr::Arrow { params, body, span } => {
            for p in params { scope.push(Binder { name: p.clone(), span: *span }); }
            let b = node(body, scope, resolve);
            for _ in params { scope.pop(); }
            format!("{{\"k\":\"arrow\",\"params\":[{}],\"body\":{},{}}}", params.iter().map(|p| format!("\"{}\"", esc(p))).collect::<Vec<_>>().join(","), b, sp(span))
        }
        Expr::Let { name, value, body, span } => {
            let v = node(value, scope, resolve);
            scope.push(Binder { name: name.clone(), span: *span });
            let b = node(body, scope, resolve);
            scope.pop();
            format!("{{\"k\":\"let\",\"name\":\"{}\",\"value\":{},\"body\":{},{}}}", esc(name), v, b, sp(span))
        }
        Expr::Typed(i, t, s) => format!("{{\"k\":\"typed\",\"e\":{},\"type\":{},{}}}", node(i, scope, resolve), ty(t), sp(s)),
        Expr::Template(parts, s) => format!("{{\"k\":\"template\",\"parts\":[{}],{}}}", parts.iter().map(|p| match p { TemplatePart::Text(t) => format!("{{\"text\":\"{}\"}}", esc(t)), TemplatePart::Expr(e) => format!("{{\"expr\":{}}}", node(e, scope, resolve)) }).collect::<Vec<_>>().join(","), sp(s)),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("file");
    let src = std::fs::read_to_string(&path).unwrap();
    match parse_source_all(&src, 1) {
        Ok(file) => {
            let f: &FnDecl = &file.fns[0];
            let mut scope: Vec<Binder> = f.params.iter().map(|p| Binder { name: p.name.clone(), span: p.span }).collect();
            let mut resolve = Vec::new();
            let body = node(&f.body, &mut scope, &mut resolve);
            let params = f.params.iter().map(|p| format!("{{\"name\":\"{}\",\"type\":{},{}}}", esc(&p.name), p.ty.as_ref().map(ty).unwrap_or("null".into()), sp(&p.span))).collect::<Vec<_>>().join(",");
            let mut out = String::new();
            let _ = write!(out, "{{\"fn\":\"{}\",\"params\":[{}],\"ret\":{},\"body\":{},\"resolve\":[{}]}}", esc(&f.name), params, ty(&f.ret), body, resolve.join(","));
            println!("{out}");
        }
        Err(errors) => for e in errors {
            println!("{{\"error\":\"{}\",\"message\":\"{}\",\"line\":{},\"col\":{}}}", e.id, esc(&e.message), e.span.line, e.span.col);
        },
    }
}
