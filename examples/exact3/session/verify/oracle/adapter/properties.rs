use crate::api::{Claim, Counterexample, Evidence, Outcome, Validation};
use crate::facts::Replay;
use crate::walk::{Input, Walk};
use contract_analyze::{check_locality, compute_footprints, expr_read_slots, Locality};
use contract_certify::{certify_property, CertVerdict};
use contract_syntax::{
    BinOp, Component, Expanded, Expr, File, PropertyDecl, PropertyForm, PropertyKind, UnOp,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
fn decide(op: u32, a: bool, b: bool, c: bool, n: u64, m: u64, x: &str, y: &str) -> u32 {
    vfy::vfy_prop(op, a, b, c, n, m, x.as_bytes(), y.as_bytes()).unwrap()
}
fn pick(op: u32, a: bool, b: bool, c: bool, n: u64, m: u64) -> u32 {
    decide(op, a, b, c, n, m, "", "")
}
fn text(op: u32, x: &str, y: &str, n: u64) -> String {
    let mut dst = vec![0; 160 + x.len() + y.len()];
    let size = vfy::vfy_prop_text(op, x.as_bytes(), y.as_bytes(), n, &mut dst).unwrap();
    assert!(size > 0 && size <= dst.len() as u64);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
fn msg(op: u32, x: &str) -> String {
    text(op, x, "", 0)
}
fn equal(x: &str, y: &str) -> bool {
    decide(11, false, false, false, 0, 0, x, y) == 1
}
fn issue(why: &str) -> String {
    let mut dst = vec![0; 128 + why.len()];
    let n = vfy::vfy_author_text(3, why.as_bytes(), &[], &[], 0, &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn read_sidecar(app: &Path) -> Result<Vec<PropertyDecl>, String> {
    let mut name = [0; 32];
    let n = vfy::vfy_author_text(1, &[], &[], &[], 0, &mut name).unwrap();
    let read = std::fs::read_to_string(app.join(std::str::from_utf8(&name[..n as usize]).unwrap()));
    let missing = read
        .as_ref()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
    match vfy::vfy_authored(0, read.is_ok(), missing, 0, 0).unwrap() {
        1 => Ok(contract::properties(&read.unwrap())
            .map_err(|e| issue(&e.to_string()))?
            .into_iter()
            .filter(|p| {
                let valid = p
                    .lines
                    .iter()
                    .all(|l| matches!(l.form, PropertyForm::OnlyWrites(_) | PropertyForm::Expr(_)));
                pick(0, valid, false, false, p.lines.len() as u64, 0) == 1
            })
            .collect()),
        2 => Ok(vec![]),
        3 => Err(issue(&read.unwrap_err().to_string())),
        _ => unreachable!(),
    }
}
#[derive(Clone, Default)]
struct Val {
    tag: u32,
    bits: u64,
    string: String,
}
impl Val {
    fn simple(tag: u32) -> Self {
        Self {
            tag,
            ..Self::default()
        }
    }
    fn string(s: String) -> Self {
        Self {
            tag: 4,
            string: s,
            ..Self::default()
        }
    }
    fn from_buf(tag: u32, word: u64, mut dst: Vec<u8>) -> Self {
        if tag == 4 {
            assert!(word <= dst.len() as u64);
            dst.truncate(word as usize);
            Self::string(String::from_utf8(dst).unwrap())
        } else {
            Self {
                tag,
                bits: word,
                string: String::new(),
            }
        }
    }
    fn render(&self, debug: bool) -> String {
        let mut dst = vec![0; 400 + self.string.len() * 12];
        let len = vfy::vfy_value_text(self.tag, self.bits, self.string.as_bytes(), debug, &mut dst)
            .unwrap();
        assert!(len > 0 && len <= dst.len() as u64);
        dst.truncate(len as usize);
        String::from_utf8(dst).unwrap()
    }
}
fn written(raw: &str) -> Val {
    let mut dst = vec![0; raw.len()];
    let mut val = [0];
    let tag = vfy::vfy_written(raw.as_bytes(), &mut val, &mut dst).unwrap();
    assert!(tag > 0);
    Val::from_buf(tag, val[0], dst)
}
fn apply(op: u32, x: &Val, y: &Val, name: &str) -> Result<Val, String> {
    let mut dst = vec![0; x.string.len() + y.string.len()];
    let mut val = [0];
    let tag = vfy::vfy_eval(
        op,
        x.tag,
        y.tag,
        x.bits,
        y.bits,
        x.string.as_bytes(),
        y.string.as_bytes(),
        &mut val,
        &mut dst,
    )
    .unwrap();
    match tag {
        1..=8 => Ok(Val::from_buf(tag, val[0], dst)),
        0 => unreachable!(),
        _ => Err(msg(tag, name)),
    }
}
type Env = Vec<(String, Val)>;
fn insert(env: &mut Env, key: &str, value: Val) {
    for (i, (old, _)) in env.iter().enumerate() {
        match decide(9, false, false, false, 0, 0, key, old) {
            17 => return env.insert(i, (key.to_owned(), value)),
            18 => {
                env[i].1 = value;
                return;
            }
            19 => (),
            _ => unreachable!(),
        }
    }
    env.push((key.to_owned(), value))
}
fn get<'a>(env: &'a Env, key: &str) -> Option<&'a Val> {
    env.iter()
        .find(|(name, _)| equal(key, name))
        .map(|(_, v)| v)
}
fn env(comp: &Component, writes: &BTreeMap<String, String>) -> Env {
    let mut result = vec![];
    for s in &comp.states {
        if let Ok(v) = eval(&s.expr, comp, &result, None, 0, true) {
            insert(&mut result, &s.name, v)
        }
    }
    for (slot, raw) in writes {
        let pos = decide(10, false, false, false, 0, 0, slot, "") as usize;
        let v = written(raw);
        insert(&mut result, slot, v.clone());
        insert(&mut result, &slot[pos..], v);
    }
    result
}
fn format_env(env: &Env) -> String {
    env.iter()
        .filter(|(k, _)| decide(10, false, false, false, 0, 0, k, "") == 0)
        .map(|(k, v)| text(19, k, &v.render(false), 0))
        .reduce(|a, b| text(20, &a, &b, 0))
        .unwrap_or_default()
}
fn eval(
    e: &Expr,
    comp: &Component,
    cur: &Env,
    old: Option<&Env>,
    depth: u64,
    literal: bool,
) -> Result<Val, String> {
    let walk = |node: &Expr| eval(node, comp, cur, old, depth + 1, literal);
    let kind = match e {
        Expr::Number(..) => 1,
        Expr::Bool(..) => 2,
        Expr::Str(..) => 3,
        Expr::None(..) => 4,
        Expr::EnumVariant { .. } => 5,
        Expr::Typed(..) => 6,
        Expr::Unary(UnOp::Neg, ..) => 7,
        Expr::Ident(..) => 8,
        Expr::Unary(UnOp::Not, ..) => 9,
        Expr::Call(..) => 10,
        Expr::Binary(..) => 11,
        Expr::Ternary(..) => 12,
        _ => 0,
    };
    let (name, count) = match e {
        Expr::Call(name, args, _) => (name.as_str(), args.len()),
        _ => ("", 0),
    };
    let action = decide(5, literal, count == 1, old.is_some(), depth, kind, name, "");
    match (action, e) {
        (1, Expr::Number(n, _)) => Ok(Val {
            tag: 1,
            bits: n.to_bits(),
            ..Val::default()
        }),
        (2, Expr::Bool(v, _)) => Ok(Val::simple(2 + u32::from(*v))),
        (3, Expr::Str(s, _)) => Ok(Val::string(s.clone())),
        (4, _) => Ok(Val::simple(5)),
        (
            5,
            Expr::EnumVariant {
                enum_name, variant, ..
            },
        ) => Ok(Val::string(text(21, enum_name, variant, 0))),
        (6, Expr::Typed(x, ..)) => walk(x),
        (7, Expr::Unary(_, x, _)) => {
            let a = walk(x)?;
            let v = apply(2, &a, &Val::default(), "");
            if literal && v.is_err() {
                Err(msg(24, ""))
            } else {
                v
            }
        }
        (8, Expr::Ident(name, _)) => {
            let value = get(cur, name);
            let d = comp.derives.iter().find(|d| equal(&d.name, name));
            match pick(7, value.is_some(), d.is_some(), false, 0, 0) {
                1 => Ok(value.unwrap().clone()),
                2 => walk(&d.unwrap().expr),
                op => Err(msg(op, name)),
            }
        }
        (9, Expr::Unary(_, x, _)) => apply(1, &walk(x)?, &Val::default(), ""),
        (10, Expr::Call(_, args, _)) => {
            let slot = match &args[0] {
                Expr::Ident(s, _) => Some(s.as_str()),
                _ => None,
            };
            let v = slot.and_then(|s| get(old.unwrap(), s));
            match pick(6, slot.is_some(), v.is_some(), false, 0, 0) {
                1 => Ok(v.unwrap().clone()),
                op => Err(msg(op, slot.unwrap_or_default())),
            }
        }
        (11, Expr::Binary(operator, a, b, _)) => {
            let op = match operator {
                BinOp::And => 3,
                BinOp::Or => 4,
                BinOp::Eq => 6,
                BinOp::Ne => 7,
                BinOp::Add => 8,
                BinOp::Sub => 9,
                BinOp::Mul => 10,
                BinOp::Div => 11,
                BinOp::Rem => 12,
                BinOp::Lt => 13,
                BinOp::Le => 14,
                BinOp::Gt => 15,
                BinOp::Ge => 16,
            };
            let x = walk(a)?;
            let y = if matches!(op, 3 | 4) {
                Val::default()
            } else {
                walk(b)?
            };
            let result = apply(op, &x, &y, &format!("{operator:?}"))?;
            if result.tag == 6 {
                walk(b)
            } else {
                Ok(result)
            }
        }
        (12, Expr::Ternary(x, y, z, _)) => match apply(5, &walk(x)?, &Val::default(), "")?.tag {
            7 => walk(y),
            8 => walk(z),
            _ => unreachable!(),
        },
        (op, _) => Err(msg(op, "")),
    }
}
pub fn check_all(
    file: &File,
    expanded: &Expanded,
    sidecar: &[PropertyDecl],
    walk: &Walk,
    replay: Replay,
) -> Vec<Claim<String>> {
    let footprints = compute_footprints(file, expanded);
    let mut names: Vec<String> = vec![];
    let mut claims = vec![];
    let inline = std::iter::once(&expanded.root)
        .chain(file.components.iter())
        .flat_map(|c| c.properties.iter().map(move |p| (c, p)));
    for (comp, prop) in inline.chain(sidecar.iter().map(|p| (&expanded.root, p))) {
        let key = text(1, &comp.name, &prop.name, 0);
        if names.iter().any(|s| equal(s, &key)) {
            continue;
        }
        names.push(key);
        let unknown = |obligation: String, detail: String| {
            Claim::authored(prop.name.clone(), Outcome::Unknown { obligation }, detail)
        };
        let checked = certify_property(file, expanded, comp, prop, &BTreeSet::new());
        let (certified, valid, n, reason) = match &checked {
            CertVerdict::Checked { certificates, .. } => (
                true,
                certificates
                    .iter()
                    .all(|c| contract_certify_validator::validate(c).is_ok()),
                certificates.len() as u64,
                String::new(),
            ),
            CertVerdict::Unknown { reason, .. } => (false, false, 0, reason.clone()),
        };
        let frames = prop
            .lines
            .iter()
            .all(|l| matches!(l.form, PropertyForm::OnlyWrites(_)));
        let expressions: Vec<_> = prop
            .lines
            .iter()
            .filter_map(|l| match &l.form {
                PropertyForm::Expr(e) => Some(e),
                _ => None,
            })
            .collect();
        let assumptions = || {
            let mut reads = BTreeSet::new();
            for e in &expressions {
                reads.extend(expr_read_slots(comp, e));
            }
            match check_locality(&footprints, &reads) {
                Locality::ComponentLocal { component } => vec![msg(22, &component)],
                Locality::WholeProgram { .. } => vec![],
            }
        };
        let code = pick(
            1,
            certified,
            valid,
            frames,
            expressions.len() as u64,
            prop.lines.len() as u64,
        );
        claims.push(match code {
            3 | 4 => {
                let (validation, mut assumes) = if code == 3 {
                    (Validation::frame(), vec![msg(2, "")])
                } else {
                    (Validation::linear_cert(), vec![msg(5, "")])
                };
                if code == 4 {
                    assumes.extend(assumptions())
                }
                Claim::authored(
                    prop.name.clone(),
                    Outcome::Held {
                        evidence: Evidence::Checked(validation),
                    },
                    text(code, "", "", n),
                )
                .assuming(&assumes)
            }
            5 => unknown(msg(8, ""), msg(23, "")),
            6 | 7 => unknown(reason, msg(code, "")),
            8 => evaluate(
                comp,
                prop,
                &expressions,
                walk,
                replay,
                &reason,
                &assumptions(),
            ),
            _ => unreachable!(),
        })
    }
    claims
}
fn evaluate(
    comp: &Component,
    prop: &PropertyDecl,
    exprs: &[&Expr],
    walk: &Walk,
    replay: Replay,
    reason: &str,
    assumes: &[String],
) -> Claim<String> {
    let make = |outcome, detail| Claim::authored(prop.name.clone(), outcome, detail);
    let unknown = |obligation, detail| make(Outcome::Unknown { obligation }, detail);
    let (kind, action) = match &prop.kind {
        PropertyKind::Always => (1, ""),
        PropertyKind::After(act) => (2, act.as_str()),
        PropertyKind::Clock => (3, ""),
        _ => (0, ""),
    };
    if pick(2, false, false, false, kind, 0) == 9 {
        return unknown(reason.into(), msg(9, ""));
    }
    let mut count = 0;
    for state in &walk.states {
        let act = state.action.as_deref();
        if decide(
            2,
            act.is_some(),
            matches!(state.path.last(), Some(Input::Timer(_))),
            false,
            kind,
            0,
            act.unwrap_or_default(),
            action,
        ) != 1
        {
            continue;
        }
        count += 1;
        let cur = env(comp, &state.writes);
        let old = state.parent.map(|p| env(comp, &walk.states[p].writes));
        for e in exprs {
            let result = eval(e, comp, &cur, old.as_ref(), 0, false);
            let tag = result.as_ref().map_or(0, |v| v.tag);
            match (pick(4, false, false, false, tag.into(), 0), result) {
                (1, _) => (),
                (12, _) => {
                    let path = &state.path;
                    let counter = Counterexample {
                        inputs: path.iter().map(Input::to_string).collect(),
                    };
                    let detail = text(12, &crate::facts::joined(path), &format_env(&cur), 0);
                    let reply = replay(path, false).and_then(|r| {
                        counter.replayed(state.observed.key, r.key, r.checkpoint, r.inputs)
                    });
                    return match (pick(8, reply.is_ok(), false, false, 0, 0), reply) {
                        (15, Ok(counterexample)) => make(
                            Outcome::False {
                                evidence: Evidence::of(walk.walked.clone()),
                                counterexample,
                            },
                            detail,
                        )
                        .assuming(assumes),
                        (16, Err(why)) => unknown(msg(15, &why), detail),
                        _ => unreachable!(),
                    };
                }
                (14, Ok(v)) => return unknown(msg(14, &v.render(true)), msg(16, "")),
                (13, Err(why)) => return unknown(text(13, &why, reason, 0), msg(17, "")),
                _ => unreachable!(),
            }
        }
    }
    match pick(3, false, false, false, count, 0) {
        10 => unknown(msg(10, reason), msg(11, "")),
        11 => make(
            Outcome::Held {
                evidence: Evidence::of(walk.walked.clone()),
            },
            text(18, "", "", count),
        )
        .assuming(assumes),
        _ => unreachable!(),
    }
}
