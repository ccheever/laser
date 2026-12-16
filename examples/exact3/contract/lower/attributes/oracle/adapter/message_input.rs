use contract_syntax::Expr;
use contract_types::Ty;
fn pair(pool: &mut String, text: &str) -> [u32; 2] {
    let at = pool.len();
    pool.push_str(text);
    [at.try_into().unwrap(), text.len().try_into().unwrap()]
}
pub fn pack(args: &[Expr], params: &[(String, Ty)], infer: impl Fn(&Expr) -> Option<Ty>) -> (Vec<u32>, Vec<u32>, String) {
    let mut facts=Vec::new();
    let mut pool = String::new();
    let count = args.len().max(params.len());
    let mut p = vec![0; 2 + 11 * count];
    p[0] = args.len().try_into().unwrap();
    p[1] = params.len().try_into().unwrap();
    for i in 0..count {
        let j = 2 + 11 * i;
        if let Some(mut x) = args.get(i) {
            let mut path = vec![];
            while let Expr::Member(inner, field, _) = x {
                path.push(field);
                x = inner;
            }
            let (kind, words) = match x {
                Expr::Ident(n, _) => (1, pair(&mut pool, n)),
                Expr::Number(n, _) => (2, [n.to_bits() as u32, (n.to_bits() >> 32) as u32]),
                Expr::Str(s, _) => (3, pair(&mut pool, s)),
                Expr::Bool(b, _) => (4, pair(&mut pool, if *b { "true" } else { "false" })),
                _ => (0, [0; 2]),
            };
            p[j] = kind;
            p[j + 1..j + 3].copy_from_slice(&words);
            p[j + 3] = p.len().try_into().unwrap();
            p[j + 4] = path.len().try_into().unwrap();
            for name in path.into_iter().rev() {
                p.extend(pair(&mut pool, name));
            }
        }
        if let Some((n, t)) = params.get(i) {
            p[j + 5..j + 7].copy_from_slice(&pair(&mut pool, n));
            p[j + 7..j + 9].copy_from_slice(&pair(&mut pool, &display(t, true)));
        }
    }
    for arg in args {
        facts.extend(match infer(arg) {
            Some(ty) => pair(&mut pool, &display(&ty, true)),
            None => [u32::MAX,0],
        });
    }
    (p, facts, pool)
}

// The contract-types algebra oracle supplies the type projection below.
pub fn display(ty: &Ty, complete: bool) -> String {
    let mut tape = input::Tape::default();
    tape.put(ty);
    let mut stack = vec![0; tape.words.len() / 4];
    let mut dst = vec![0; 128];
    loop {
        let n = cl_ffi::cl_attrs_type_text(
            &tape.words,
            tape.pool.as_bytes(),
            complete,
            &mut stack,
            &mut dst,
        )
        .unwrap();
        if n == u32::MAX {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        assert_eq!(dst.len(), n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
pub(crate) fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}
mod input {
    use crate::Ty;
    use contract_syntax::IdCarrier;

    pub fn id(t: &Ty) -> (&str, u32) {
        match t {
            Ty::Id(n, c) => (n, (*c == IdCarrier::Number) as u32),
            _ => ("", 0),
        }
    }

    #[derive(Default)]
    pub struct Tape {
        pub words: Vec<u32>,
        pub pool: String,
    }
    impl Tape {
        fn row(&mut self, t: u32, n: u32, text: &str) {
            self.words
                .extend([t, n, u32::try_from(self.pool.len()).expect("handler projection exceeds u32"), u32::try_from(text.len()).expect("handler projection exceeds u32")]);
            self.pool.push_str(text);
        }
        pub fn put(&mut self, t: &Ty) {
            let mut stack = vec![Some(t)];
            while let Some(next) = stack.pop() {
                let Some(t) = next else {
                    self.row(14, 0, "");
                    continue;
                };
                match t {
                    Ty::Enum(v) => {
                        self.row(0, u32::try_from(v.len()).expect("handler projection exceeds u32"), "");
                        for s in v {
                            self.row(13, 0, s)
                        }
                        self.row(14, 0, "");
                    }
                    Ty::Id(..) => {
                        let (name, c) = id(t);
                        self.row(1, c, name)
                    }
                    Ty::Record(n) | Ty::TaggedEnum(n) => self.row(super::tag(t), 0, n),
                    Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => {
                        self.row(
                            super::tag(t),
                            match t {
                                Ty::BoundedList(_, n) => *n,
                                _ => 0,
                            },
                            "",
                        );
                        stack.extend([None, Some(x.as_ref())]);
                    }
                    Ty::Action(None) => self.row(11, u32::MAX, ""),
                    Ty::Action(Some(ps)) => {
                        self.row(11, u32::try_from(ps.len()).expect("handler projection exceeds u32"), "");
                        stack.push(None);
                        stack.extend(ps.iter().rev().map(Some));
                    }
                    _ => self.row(super::tag(t), 0, ""),
                }
            }
        }
    }
}
