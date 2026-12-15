use crate::Ty;
pub(crate) use events_ffi::ffi as k;
type Query = fn(&[u32], &[u8], &[u8], &[u8], &[u8], &mut [u8]) -> Result<u64, k::LaserError>;
pub(crate) fn ask(f: Query, p: &[u32], a: &str, b: &str, c: &str, d: &str) -> (u32, String) {
    let mut dst = vec![0; 256];
    loop {
        let word = f(
            p,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            d.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(word as u32 as usize);
        return ((word >> 32) as u32, String::from_utf8(dst).unwrap());
    }
}
fn field(raw: &str) -> Ty {
    match raw.split_at(1) {
        ("n", _) => Ty::Number,
        ("s", _) => Ty::String,
        ("b", _) => Ty::Bool,
        ("@", name) => Ty::Record(name.into()),
        ("*", inner) => Ty::List(Box::new(field(inner))),
        ("?", inner) => Ty::Option(Box::new(field(inner))),
        ("=", names) => Ty::Enum(names.split('|').map(String::from).collect()),
        _ => unreachable!(),
    }
}
pub(crate) fn declare(mode: u32, shapes: &mut crate::Shapes) {
    for i in 0.. {
        let (code, row) = ask(k::ct_ev_declare, &[mode, i, 0], "", "", "", "");
        if code == 0 {
            return;
        }
        let mut parts = row.split(' ');
        let name = parts.next().unwrap();
        if shapes.map.contains_key(name) {
            let (action, _) = ask(k::ct_ev_declare, &[mode, i, 1], "", "", "", "");
            if action == 2 {
                continue;
            }
            assert_eq!(action, 1);
        }
        let fields = parts
            .map(|part| {
                let (key, value) = part.split_once(':').unwrap();
                (key.into(), field(value))
            })
            .collect();
        shapes.map.insert(name.into(), fields);
    }
}

use crate::{infer, Scope, Shapes, TypeError};
use contract_syntax::{Expr, Span};
#[path = "command_input.rs"]
mod input;

pub(crate) fn command(
    mode: u32,
    name: &str,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    result: &Ty,
    span: Span,
) -> Result<(), TypeError> {
    let mut loan = input::Projection::new(mode, args, result, s);
    let mut answers = vec![None; args.len()];
    let mut dst = vec![0; 256];
    loop {
        let word = k::ct_ev_command(
            &loan.words,
            name.as_bytes(),
            loan.pool.as_bytes(),
            loan.field.as_bytes(),
            b"",
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        let i = word as u32 as usize;
        let code = word >> 32;
        match code {
            0 => return Ok(()),
            1 | 10 => {
                let x = if code == 10 {
                    input::value(&args[i])
                } else {
                    &args[i]
                };
                let t = infer(x, scope, s)?;
                loan.reply(i, &t);
                answers[i] = Some(t);
            }
            2 => loan.accepts(i, answers[i].as_ref().unwrap(), &args[i], scope, s),
            _ => {
                let id = match code & 15 {
                    3 => "type-set-range-text",
                    4 => "type-set-selection-range",
                    5 => "type-popover-command",
                    6 => "type-frame-command",
                    7 => "type-media-command",
                    8 => "type-activity-result",
                    9 => "type-activity-send",
                    _ => unreachable!(),
                };
                let at = match code >> 4 {
                    0 => span,
                    n => args[n as usize - 1].span(),
                };
                return crate::err(id, std::str::from_utf8(&dst[..i]).unwrap(), at);
            }
        }
    }
}

#[path = "resource_input.rs"]
pub(crate) mod resource_input;
pub(crate) use input::tag;
pub(crate) fn reference(scope: &Scope, name: &str) -> (u32, u32) {
    match scope.lookup(name) {
        Some((crate::Ref::Resource(i), _)) => (2, i),
        Some((crate::Ref::Mutation(i), _)) => (3, i),
        Some(_) => (0, 0),
        None => (u32::MAX, 0),
    }
}
