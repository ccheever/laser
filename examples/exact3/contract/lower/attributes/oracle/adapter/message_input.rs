use contract_types::Ty;
use contract_syntax::Expr;
fn pair(pool: &mut String, text: &str) -> [u32; 2] {
    let at = pool.len();
    pool.push_str(text);
    [at.try_into().unwrap(), text.len().try_into().unwrap()]
}
pub fn pack(args: &[Expr], params: &[(String, Ty)], types: &[Option<Ty>]) -> (Vec<u32>, String) {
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
            if t.is_complete() {
                p[j + 7..j + 9].copy_from_slice(&pair(&mut pool, &t.to_string()));
            }
        }
        if let Some(Some(t)) = types.get(i) {
            if t.is_complete() {
                p[j + 9..j + 11].copy_from_slice(&pair(&mut pool, &t.to_string()));
            }
        }
    }
    (p, pool)
}
