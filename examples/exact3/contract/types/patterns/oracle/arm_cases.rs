use super::*;
use crate::{
    match_arms::{self as m, MatchKind as K},
    Ref, Scope,
};
use contract_syntax::ast::vnext::{MatchPattern as P, OutcomeSubject};
use std::collections::BTreeSet;

fn classify(sh: &Shapes) {
    for t in [
        Ty::Bool,
        Ty::String,
        Ty::Unknown,
        Ty::Number,
        Ty::Enum(vec!["x".into()]),
        Ty::TaggedEnum("T".into()),
        Ty::TaggedEnum("M".into()),
        Ty::Option(Box::new(Ty::Number)),
    ] {
        for mode in 0..9 {
            let mut scope = Scope::default();
            let gt = match mode {
                0..=3 => Ty::Bool,
                4 => Ty::Unknown,
                _ => Ty::Number,
            };
            scope.push(vec![
                ("val".into(), Ref::Param(0), t.clone()),
                ("gate".into(), Ref::Param(1), gt.clone()),
            ]);
            let subject = Expr::Ident(if mode == 8 { "missing" } else { "val" }.into(), site(1));
            let outcome = (mode != 0).then(|| OutcomeSubject {
                name: "a".into(),
                is_mutation: mode % 2 == 0,
                gate: (mode > 2).then(|| {
                    Box::new(Expr::Ident(
                        if mode == 7 { "bad" } else { "gate" }.into(),
                        site(2),
                    ))
                }),
            });
            let result = m::classify(&subject, outcome.as_ref(), &scope, sh);
            #[cfg(not(record_vectors))]
            println!("class {:?}", result);
            let err = result.as_ref().err();
            if mode > 2 {
                if mode == 7 {
                    continue;
                }
                let failure = err.filter(|e| e.id == "type-condition");
                record(
                    "classify",
                    &[0, input::tag(&gt)],
                    "",
                    &gt.to_string(),
                    "",
                    "",
                    if failure.is_some() { 8 } else { 0 },
                    failure.map_or(&[], |e| e.message.as_bytes()),
                );
                if failure.is_some() {
                    continue;
                }
            }
            let (p, en) = input::subject(&t, outcome.as_ref(), sh);
            let code = match &result {
                Ok(K::Unknown) => 0,
                Ok(K::Outcome {
                    is_mutation: false, ..
                }) => 1,
                Ok(K::Outcome {
                    ok_ty: Ty::Unknown, ..
                }) => 3,
                Ok(K::Outcome { .. }) => 2,
                Ok(K::TaggedEnum(_)) => 4,
                Ok(K::StringEnum(_)) => 5,
                Ok(K::String) => 6,
                Err(e) => match e.id {
                    "type-unknown-enum" => 9,
                    "type-match-subject" => 10,
                    _ => continue,
                },
            };
            record(
                "classify",
                &p,
                &en,
                &t.to_string(),
                "",
                "",
                code,
                err.map_or(&[], |e| e.message.as_bytes()),
            )
        }
    }
}
fn cover(kind: &K, sh: &Shapes, set: &BTreeSet<String>, wild: bool) {
    let e = m::check_exhaustive(kind, set, wild, site(12), sh).err();
    let (x, b, c, d) = input::arm(kind, &P::Wildcard, sh, set, wild, false);
    record(
        "cover",
        &x.p,
        &x.a,
        b,
        c,
        d,
        e.is_some() as u32,
        e.as_ref().map_or(&[], |e| e.message.as_bytes()),
    )
}
fn one(kind: &K, sh: &Shapes, pat: &P, prior: &BTreeSet<String>, wild: bool, loose: bool) {
    let (x, b, c, d) = input::arm(kind, pat, sh, prior, wild, loose);
    let (mut set, mut wildcard) = (prior.clone(), wild);
    let result = if loose {
        Ok(m::arm_bindings_lenient(kind, pat, sh))
    } else {
        m::check_arm_pattern(kind, pat, site(17), sh, &mut set, &mut wildcard)
    };
    #[cfg(not(record_vectors))]
    println!("arm {:?} {:?} {:?}", result, set, wildcard);
    let mut out = ((set.len() - prior.len()) as u32).to_le_bytes().to_vec();
    let op = match result {
        Ok(binds) => {
            for (key, t) in binds {
                let slot = pat.bindings().iter().position(|b| *b == key).unwrap();
                let src = match t {
                    Ty::Unknown => 0,
                    Ty::Record(ref s) if s == "Failure" => 2,
                    Ty::Number => 1,
                    _ => {
                        let K::TaggedEnum(name) = kind else {
                            unreachable!()
                        };
                        sh.tagged_enums[name]
                            .iter()
                            .position(|r| r.1.get(slot).is_some_and(|(_, v)| *v == t))
                            .unwrap() as u32
                            + 3
                    }
                };
                out.extend((slot as u32).to_le_bytes());
                out.extend(src.to_le_bytes());
            }
            (wildcard && !wild) as u32
        }
        Err(e) => {
            out.extend(e.message.as_bytes());
            match e.id {
                "type-match-duplicate" => 2,
                "type-match-unreachable" => 3,
                "type-match-variant" => 4,
                "type-match-arity" => 5,
                _ => panic!("{:?}", e),
            }
        }
    };
    record("arm", &x.p, &x.a, b, c, d, op, &out)
}
fn variant(q: Option<&str>, name: &str, bindings: &[&str]) -> P {
    P::Variant {
        qualifier: q.map(str::to_owned),
        variant: name.into(),
        bindings: bindings.iter().map(|s| s.to_string()).collect(),
    }
}
fn lits(keys: &[&str]) -> P {
    P::StrLits(keys.iter().map(|s| s.to_string()).collect())
}
pub fn shape() -> Shapes {
    let mut sh = Shapes::default();
    sh.tagged_enums.insert(
        "T".into(),
        vec![
            ("Zero".into(), vec![]),
            (
                "Pair".into(),
                vec![("a".into(), Ty::String), ("b".into(), Ty::Bool)],
            ),
            ("One".into(), vec![("c".into(), Ty::Unit)]),
        ],
    );
    sh
}
pub fn run() {
    let sh = shape();
    classify(&sh);
    let mut kinds = vec![
        K::Unknown,
        K::String,
        K::StringEnum(vec!["a".into(), "b".into(), "ñ".into()]),
        K::TaggedEnum("T".into()),
    ];
    for i in 0..4 {
        kinds.push(K::Outcome {
            name: "r".into(),
            is_mutation: i & 1 != 0,
            has_gate: i & 2 != 0,
            ok_ty: Ty::Number,
        })
    }
    let mut pats = vec![
        P::Wildcard,
        lits(&[]),
        lits(&["a"]),
        lits(&["a", "b", "ñ"]),
        lits(&["a", "b", "a"]),
        lits(&["b", "q"]),
        lits(&["x"]),
        lits(&["a", "a"]),
        lits(&["ñ", "b"]),
    ];
    for name in [
        "Pair", "Zero", "One", "Ok", "Pending", "Idle", "Failed", "Missing",
    ] {
        for bindings in [
            &[][..],
            &["_"],
            &["x"],
            &["x", "y"],
            &["_", "y"],
            &["x", "_", "z"],
        ] {
            pats.push(variant(None, name, bindings))
        }
        for q in ["T", "Outcome", "Other", ""] {
            pats.push(variant(Some(q), name, &["x"]))
        }
    }
    let empty = BTreeSet::new();
    for k in &kinds {
        for pat in &pats {
            one(k, &sh, pat, &empty, false, false);
            one(k, &sh, pat, &empty, false, true);
            if let Some(s) = pat.variant_name() {
                one(k, &sh, pat, &[s.to_string()].into(), false, false)
            }
        }
        one(k, &sh, &P::Wildcard, &empty, true, false);
        one(
            k,
            &sh,
            &lits(&["a", "b"]),
            &["b".to_string()].into(),
            false,
            false,
        );
        one(k, &sh, &variant(None, "Ok", &["x"]), &empty, true, false);
        cover(k, &sh, &empty, true);
        for family in [
            &["a", "b", "ñ"][..],
            &["Ok", "Pending", "Failed", "Idle"],
            &["Zero", "Pair", "One"],
        ] {
            for mask in 0..1 << family.len() {
                let set = family
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, s)| s.to_string())
                    .collect();
                cover(k, &sh, &set, false);
            }
        }
    }
    one(
        &K::TaggedEnum("absent".into()),
        &sh,
        &variant(None, "Pair", &["x"]),
        &empty,
        false,
        true,
    );
}
