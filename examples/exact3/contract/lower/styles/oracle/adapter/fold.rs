use contract_syntax::{Expr, FnDecl};
use crate::lower_fold_graph::FoldGraph;
#[cfg(test)]
use exact_plan::strings::MAX_STRING;

struct Reply {
    status: u32,
    words: Vec<u64>,
    bytes: Vec<u8>,
}

impl Reply {
    fn limit(&self) -> Option<Limit> {
        match self.status {
            0 | 1 => None,
            2 => Some(Limit::Visits),
            3 => Some(Limit::Depth),
            4 => Some(Limit::Bytes),
            _ => unreachable!(),
        }
    }

    fn string(&self) -> Option<String> {
        if self.status != 0 {
            return None;
        }
        assert_eq!(self.words[6], 3);
        let start = (self.words[7] >> 32) as usize;
        let size = self.words[7] as u32 as usize;
        Some(std::str::from_utf8(&self.bytes[start..start + size]).unwrap().into())
    }
}

fn evaluate<'a>(
    e: &'a Expr,
    lookup: &impl Fn(&str) -> Option<(&'a FnDecl, &'a Expr)>,
    mode: u32,
) -> Reply {
    let graph = FoldGraph::build(e, lookup);
    let mut words = vec![0; 128];
    let mut bytes = vec![0; 256];
    loop {
        let status = cl_ffi::cl_styles_fold(&graph.data, mode, &mut words, &mut bytes).unwrap();
        match status {
            6 => words.resize(words.len().checked_mul(2).unwrap(), 0),
            7 => bytes.resize(bytes.len().checked_mul(2).unwrap(), 0),
            0..=4 => {
                crate::tags::record("fold");
                return Reply { status, words, bytes };
            }
            _ => panic!("invalid projected fold graph"),
        }
    }
}

pub(crate) fn constant(e: &Expr, fns: &[FnDecl]) -> Option<String> {
    // Keep declaration order, including repeated names. Avoid packing
    // the table when the expression contains no function reference.
    let names = std::cell::OnceCell::<Vec<u8>>::new();
    let lookup = |name: &str| {
        let keys = names.get_or_init(|| {
            let mut keys = Vec::new();
            for decl in fns {
                keys.extend(u32::try_from(decl.name.len()).unwrap().to_le_bytes());
                keys.extend(decl.name.as_bytes());
            }
            keys
        });
        let index = cl_ffi::cl_styles_class_find(keys, name.as_bytes()).unwrap();
        crate::tags::record("fold_find");
        match index {
            0 => None,
            u32::MAX => panic!("invalid function names"),
            n => {
                let decl = &fns[(n - 1) as usize];
                Some((decl, &decl.body))
            }
        }
    };
    evaluate(e, &lookup, 0).string()
}

pub(crate) fn constant_template<'a>(
    e: &'a Expr,
    fns: &impl Fn(&str) -> Option<(&'a FnDecl, &'a Expr)>,
) -> Option<String> {
    evaluate(e, fns, 1).string()
}

pub(crate) fn computed_string<'a>(
    e: &'a Expr,
    fns: &impl Fn(&str) -> Option<(&'a FnDecl, &'a Expr)>,
) -> Option<String> {
    evaluate(e, fns, 2).string()
}

pub(crate) fn condition<'a>(
    e: &'a Expr,
    fns: &impl Fn(&str) -> Option<(&'a FnDecl, &'a Expr)>,
    #[cfg(test)] calls: &mut usize,
) -> Result<Option<bool>, Limit> {
    #[cfg(test)]
    { *calls += 1; }
    let reply = evaluate(e, fns, 3);
    if let Some(limit) = reply.limit() { return Err(limit); }
    Ok((reply.status == 0).then(|| {
        assert_eq!(reply.words[6], 2);
        reply.words[7] != 0
    }))
}

// The pinned private fault-injection test uses the raw value, visit
// balance and string construction counter. The seed toggles the same
// byte-limit gate as the original test. Production never uses this mode.
#[cfg(test)]
const FOLD_STEPS: usize = 4096;

#[cfg(test)]
#[derive(Debug, Clone, PartialEq)]
enum Constant<'a> {
    Bool(bool),
    Number(f64),
    Str(std::borrow::Cow<'a, str>),
}

#[cfg(test)]
struct Budget {
    steps: usize,
    exhausted: Option<Limit>,
    constructed: usize,
    skip_string_limit: bool,
}

#[cfg(test)]
impl Budget {
    fn new() -> Self {
        Self {
            steps: cl_ffi::cl_styles_fold_budget().unwrap() as usize,
            exhausted: None,
            constructed: 0,
            skip_string_limit: false,
        }
    }
}

#[cfg(test)]
fn fold<'a, const SVG: bool>(
    e: &'a Expr,
    fns: &impl Fn(&str) -> Option<(&'a FnDecl, &'a Expr)>,
    env: &mut Vec<(&'a str, Constant<'a>)>,
    depth: usize,
    budget: &mut Budget,
) -> Option<Constant<'a>> {
    assert!(env.is_empty() && depth == 0 && budget.steps == FOLD_STEPS);
    let mode = if SVG { 4 + u32::from(budget.skip_string_limit) } else { 6 };
    let reply = evaluate(e, fns, mode);
    budget.steps = reply.words[0] as usize;
    budget.constructed = reply.words[8] as usize;
    budget.exhausted = reply.limit();
    if reply.status != 0 { return None; }
    Some(match reply.words[6] {
        1 => Constant::Number(f64::from_bits(reply.words[7])),
        2 => Constant::Bool(reply.words[7] != 0),
        3 => Constant::Str(reply.string().unwrap().into()),
        _ => unreachable!(),
    })
}
