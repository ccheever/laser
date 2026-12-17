//! @ref LLP 0049.009.000#revision — bounded, native-only caller grammar.
//! Scalar expressions and array operations belong to the imported K module.
use super::{
    Line, Result,
    expressions::{name, parameters, parts},
    imports,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Slot,
    Word(u8),
    Slice(u8),
}

#[derive(Clone, Debug)]
pub struct Param<'s> {
    pub name: &'s str,
    pub edit: bool,
    pub kind: Kind,
}

pub struct Shape<'s> {
    pub capacity: &'s str,
    pub buffers: Vec<(&'s str, u32)>,
    pub metadata: Vec<&'s str>,
}

pub struct Program<'s> {
    pub imports: Vec<&'s str>,
    pub shape: Shape<'s>,
    pub functions: Vec<Function<'s>>,
}

pub struct Function<'s> {
    pub name: &'s str,
    pub params: Vec<Param<'s>>,
    pub body: Vec<Statement<'s>>,
}

pub struct Argument<'s> {
    pub label: &'s str,
    pub edit: bool,
    pub root: &'s str,
    pub field: Option<&'s str>,
}

pub enum Test<'s> {
    Live(&'s str, bool),
    Compare(&'s str, &'s str, u64),
    Acquire(&'s str, &'s str),
}

pub enum Step<'s> {
    Guard(Test<'s>, Vec<Statement<'s>>),
    Call(&'s str, &'s str, Vec<Argument<'s>>),
    Take(&'s str, &'s str),
    Put(&'s str, &'s str),
    Release(&'s str),
    Return(&'s str),
}

pub struct Statement<'s> {
    pub line: usize,
    pub step: Step<'s>,
}

pub fn literal(s: &str) -> Option<u64> {
    if let Some(hex) = s.strip_prefix("0x") {
        u64::from_str_radix(hex, 16).ok()
    } else {
        s.parse().ok()
    }
}

fn id(s: &str) -> Result<&str> {
    if name(s)
        && !matches!(
            s,
            "let" | "if" | "edit" | "not" | "return" | "live" | "storage" | "pub" | "fn"
        )
    {
        Ok(s)
    } else {
        Err(format!("invalid storage name {s}"))
    }
}

fn argument<'s>(tokens: &[&'s str]) -> Result<Argument<'s>> {
    let rest = tokens.strip_prefix(&["edit"]).unwrap_or(tokens);
    let (label, root, field) = match rest {
        [label, ":", root, ".", field] => (label, root, Some(id(field)?)),
        [label, ":", root] => (label, root, None),
        [label, ":"] => (label, label, None),
        _ => return Err("expected a named argument or field".into()),
    };
    Ok(Argument {
        label: id(label)?,
        edit: rest.len() != tokens.len(),
        root: id(root)?,
        field,
    })
}

fn test<'s>(t: &[&'s str]) -> Result<Test<'s>> {
    Ok(match t {
        ["not", s, ".", "acquire", "(", n, ")"] => Test::Acquire(id(s)?, id(n)?),
        ["not", s, ".", "live"] => Test::Live(id(s)?, false),
        [s, ".", "live"] => Test::Live(id(s)?, true),
        [x, op @ ("!=" | "==" | ">" | "<"), k] => {
            Test::Compare(id(x)?, op, literal(k).ok_or("expected integer literal")?)
        }
        _ => return Err("expected live, acquisition or scalar guard".into()),
    })
}

fn statement<'s>(t: &[&'s str], line: usize, nested: &[Line<'s>]) -> Result<Step<'s>> {
    if !nested.is_empty() {
        let ["if", cond @ .., ":"] = t else {
            return Err("only guards have nested bodies".into());
        };
        return Ok(Step::Guard(test(cond)?, block(nested, nested[0].depth)?));
    }
    Ok(match t {
        ["if", cond @ .., ":", "return", x] => Step::Guard(
            test(cond)?,
            vec![Statement {
                line,
                step: Step::Return(x),
            }],
        ),
        ["let", x, "=", s, ".", "take", "(", ")"] => Step::Take(id(x)?, id(s)?),
        [s, ".", "put", "(", x, ")"] => Step::Put(id(s)?, id(x)?),
        [s, ".", "release", "(", ")"] => Step::Release(id(s)?),
        ["return", x] => Step::Return(x),
        ["let", x, "=", f, "(", args @ .., ")"] => {
            let args = if args.is_empty() {
                vec![]
            } else {
                parts(args, ",")
                    .into_iter()
                    .map(argument)
                    .collect::<Result<_>>()?
            };
            Step::Call(id(x)?, id(f)?, args)
        }
        _ => return Err("expected storage operation, named call, guard or return".into()),
    })
}

fn block<'s>(mut rows: &[Line<'s>], depth: usize) -> Result<Vec<Statement<'s>>> {
    let mut body = vec![];
    while let Some((r, rest)) = rows.split_first() {
        let line = r.number;
        let n = rest.iter().take_while(|x| x.depth > depth).count();
        if r.depth != depth || (n > 0 && rest[0].depth != depth + 1) {
            return Err(format!("K line {line}: wrong storage indentation"));
        }
        let step =
            statement(&r.tokens, line, &rest[..n]).map_err(|e| format!("K line {line}: {e}"))?;
        body.push(Statement { line, step });
        rows = &rest[n..];
    }
    Ok(body)
}

fn parameter<'s>(p: super::expressions::Parameter<'_, 's>, owner: &str) -> Result<Param<'s>> {
    let kind = match p.ty {
        [ty] if *ty == owner => Kind::Slot,
        ["u32"] if !p.edit => Kind::Word(32),
        ["u64"] if !p.edit => Kind::Word(64),
        ["Slice", "[", "u32", "]"] => Kind::Slice(32),
        ["Slice", "[", "u64", "]"] => Kind::Slice(64),
        _ => return Err(format!("unsupported storage parameter {}", p.name)),
    };
    Ok(Param {
        name: id(p.name)?,
        edit: p.edit,
        kind,
    })
}

pub fn parse<'s>(source: &'s str, module: &str) -> Result<Program<'s>> {
    let lines = imports::import_rows(source)?;
    let lines: Vec<_> = lines.into_iter().filter(|r| !r.tokens.is_empty()).collect();
    let mut rows = &lines[..];
    let mut imports = vec![];
    while let Some((r, rest)) = rows.split_first() {
        let ["from", file, "import", names @ ..] = r.tokens.as_slice() else {
            break;
        };
        if r.depth != 0 || imports::sibling(file) != Some(module) {
            return Err(format!(
                "K line {}: expected sibling {module}.lsrk",
                r.number
            ));
        }
        imports.extend(names.iter().step_by(2).copied());
        rows = rest;
    }
    if imports.is_empty() {
        return Err("storage needs an explicit kernel import".into());
    }
    let Some((r, rest)) = rows.split_first() else {
        return Err("missing storage declaration".into());
    };
    let ["storage", owner, "(", cap, ":", "u32", ")", ":"] = r.tokens.as_slice() else {
        return Err("expected storage Name(capacity:u32):".into());
    };
    if r.depth != 0
        || !id(owner)?.starts_with(|c: char| c.is_ascii_uppercase())
        || *owner == "Slice"
    {
        return Err("expected a top-level nominal storage type".into());
    }
    let mut shape = Shape {
        capacity: id(cap)?,
        buffers: vec![],
        metadata: vec![],
    };
    let mut fields = BTreeSet::from([*cap]);
    rows = rest;
    while let Some((r, rest)) = rows.split_first() {
        if r.depth == 0 {
            break;
        }
        let fail = || format!("K line {}: invalid or duplicate storage field", r.number);
        let field = id(r.tokens[0])?;
        if r.depth != 1 || !fields.insert(field) {
            return Err(fail());
        }
        match r.tokens.as_slice() {
            [_, ":", "u64"] => shape.metadata.push(field),
            [_, ":", "Buffer", "[", "u64", ",", extent @ .., "]"] if shape.metadata.is_empty() => {
                let m = match extent {
                    [n] if n == cap => 1,
                    [k, "*", n] if n == cap => {
                        k.parse::<u32>().ok().filter(|x| *x > 0).ok_or_else(fail)?
                    }
                    _ => return Err(fail()),
                };
                shape.buffers.push((field, m));
            }
            _ => return Err(fail()),
        }
        rows = rest;
    }
    if shape.buffers.is_empty() {
        return Err("storage needs at least one buffer".into());
    }
    let mut functions = vec![];
    while let Some((r, rest)) = rows.split_first() {
        let ["pub", "fn", f, "(", args @ .., ")", "->", "u64", ":"] = r.tokens.as_slice() else {
            return Err(format!(
                "K line {}: expected public storage function returning u64",
                r.number
            ));
        };
        let n = rest.iter().take_while(|x| x.depth > 0).count();
        let params = parameters(args)?
            .into_iter()
            .map(|p| parameter(p, owner))
            .collect::<Result<_>>()?;
        functions.push(Function {
            name: id(f)?,
            params,
            body: block(&rest[..n], 1)?,
        });
        rows = &rest[n..];
    }
    if functions.is_empty() {
        return Err("storage needs a function".into());
    }
    Ok(Program {
        imports,
        shape,
        functions,
    })
}
