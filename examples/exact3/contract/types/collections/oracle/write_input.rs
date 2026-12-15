use super::lookup_input;
use crate::{records, Scope, Shapes, Ty};
use contract_syntax::{CollectionDecl, CollectionWrite, Expr, Span};
pub struct Loan<'a> {
    pub p: Vec<u32>,
    pub pool: String,
    pub decl: Option<&'a CollectionDecl>,
    pub name: &'a str,
    pub key: &'a str,
}
fn part(pool: &mut String, text: &str) -> [u32; 2] {
    let n = pool.len() as u32;
    pool.push_str(text);
    [n, text.len() as u32]
}
impl<'a> Loan<'a> {
    pub fn new(w: &'a CollectionWrite, args: &[Expr], scope: &Scope, s: &'a Shapes) -> Self {
        let x = s.collections.as_ref().unwrap();
        let decl = x.collection(&w.target, w.target_span);
        let shape = decl.map_or("", |d| d.shape.as_str());
        let key = decl.map_or("", |d| d.key.as_str());
        let served = decl.and_then(|d| d.served.as_ref());
        let name = w.result.as_ref().map_or("", |(n, _)| n.as_str());
        let collection = w.result.as_ref().and_then(|(n, at)| x.collection(n, *at));
        let (call, ctor, base) = match args.first() {
            Some(Expr::Call(n, fs, _)) => (1, n.as_str(), records::base(fs).is_some() as u32),
            _ => (0, "", 0),
        };
        let fields = s.map.get(shape).map_or(&[][..], |v| v.as_slice());
        let mut pool = String::new();
        let mut p = vec![
            lookup_input::operation(w.op),
            decl.is_some() as u32,
            scope.lookup(&w.target).is_some() as u32,
            served.is_some() as u32,
            w.result.is_some() as u32,
            collection.is_some() as u32,
            s.fns.contains_key(name) as u32,
            s.map.contains_key(name) as u32,
            s.tagged_enums.contains_key(name) as u32,
            s.effects.contains(name) as u32,
            args.len() as u32,
            call,
            base,
            records::is_record_call(shape, s) as u32,
            0,
            fields.len() as u32,
        ];
        p.extend(part(&mut pool, shape));
        p.extend(part(&mut pool, served.map_or("", |d| d.source.as_str())));
        p.extend(part(&mut pool, ctor));
        p.extend([0; 4]);
        p.extend(args.iter().map(|a| matches!(a, Expr::NamedArg(..)) as u32));
        for (n, _) in fields {
            p.extend(part(&mut pool, n))
        }
        Self {
            p,
            pool,
            decl,
            name,
            key,
        }
    }
    pub fn shadow(&mut self, kind: &str, at: Span) {
        self.p[2] = 2;
        self.p[22..24].copy_from_slice(&part(&mut self.pool, kind));
        self.p[24..26].copy_from_slice(&part(&mut self.pool, &at.to_string()));
    }
    pub fn inferred(&mut self, t: &Ty) {
        self.p[14] = match t {
            Ty::String => 1,
            Ty::Enum(_) => 2,
            _ => 3,
        };
    }
}
