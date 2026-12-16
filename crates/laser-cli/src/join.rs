//! @ref LLP 0043.039.000#revision — join two snapshots in one flat
//! namespace. Neither a module search nor a way to defer a missing call.
use crate::{Target, byte_offset_to_line_col};
use laser_ir::{IrModule, Severity, elaborate_for_width, elaborate_joined_k, elaborate_k};
use laser_sunfish::SunfishCache;
use laser_syntax::{
    Item, ParamMode, Span, TokenKind,
    compact::{self, SourceMap},
    format_source, lex, parse,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub(super) fn fragment(args: &[String]) -> Option<&str> {
    args.iter().find_map(|s| s.strip_prefix("--join-beam="))
}

pub(super) fn command(cmd: &str, args: &[String]) -> i32 {
    let (path, file, target) = match inputs(cmd, args) {
        Ok(inputs) => inputs,
        Err(e) => {
            eprintln!("--join-beam: {e}");
            return 2;
        }
    };
    if cmd == "build" {
        return crate::build_cmd::cmd_build(args, false, target);
    }
    match load(path, file, target).and_then(|(m, _)| view(&m, target)) {
        Ok(text) => {
            eprintln!(
                "Inspection only. For execution use laser build {path} --join-beam={file} with the same target."
            );
            print!("{text}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

fn inputs<'a>(cmd: &str, args: &'a [String]) -> Result<(&'a str, &'a str, Target), String> {
    let usage = "expected lower-k or build FILE.lsrk --join-beam=FILE.lsr";
    let Some((path, rest)) = args.split_first() else {
        return Err(usage.into());
    };
    if !matches!(cmd, "lower-k" | "build") || path.starts_with('-') || !path.ends_with(".lsrk") {
        return Err(usage.into());
    }
    let mut seen = BTreeSet::new();
    let mut iter = rest.iter();
    while let Some(option) = iter.next() {
        let key = option.split('=').next().unwrap();
        if !seen.insert(key) {
            return Err(format!("repeated {key}"));
        }
        match option.as_str() {
            s if s.starts_with("--join-beam=") || s.starts_with("--target=") => (),
            "--target" => {
                iter.next().ok_or("expected target")?;
            }
            "--release" | "--lean" | "--tier1-only" | "--force-all-checks" if cmd == "build" => (),
            "--emit-abi" | "--static-lib" | "-o" if cmd == "build" => {
                iter.next()
                    .filter(|s| !s.starts_with('-') && !s.is_empty())
                    .ok_or("expected output path")?;
            }
            _ => return Err(format!("unsupported option {option}. {usage}")),
        }
    }
    let file = fragment(args)
        .filter(|s| s.ends_with(".lsr"))
        .ok_or(usage)?;
    if [file, path]
        .iter()
        .any(|s| s.contains(['\n', '\r']) || s.contains("*/"))
    {
        return Err("invalid source path".into());
    }
    let target = Target::parse("build", args)?;
    if seen.contains("-o") && target != Target::Wasm32 {
        return Err("-o requires --target=wasm32".into());
    }
    Ok((path, file, target))
}

fn read(path: &str) -> Result<String, String> {
    if !Path::new(path).is_file() {
        return Err(format!("{path}: expected a regular source file"));
    }
    fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn location(file: &str, src: &str, offset: u32) -> String {
    format!("{file}:{}", byte_offset_to_line_col(src, offset).0)
}

fn checked(m: &IrModule, at: impl Fn(Span) -> String) -> Result<(), String> {
    if let Some(d) = m.diagnostics.iter().find(|d| d.severity == Severity::Error) {
        return Err(format!("{}: [{}] {}", at(d.span), d.code, d.message));
    }
    Ok(())
}

fn declare(names: &mut BTreeMap<String, String>, name: &str, at: String) -> Result<(), String> {
    if crate::host_cmd::reserved(name) || name.starts_with("__") {
        return Err(format!("{at}: reserved name {name} in joined source"));
    }
    if let Some(first) = names.insert(name.to_owned(), at.clone()) {
        return Err(format!(
            "{at}: duplicate {name}, already defined at {first}"
        ));
    }
    Ok(())
}

fn item_span(item: &Item) -> Span {
    match item {
        Item::Use(d) => d.span,
        Item::Record(d) => d.span,
        Item::Sum(d) => d.span,
        Item::TypeAlias(d) => d.span,
        Item::Extern(d) => d.span,
        Item::Const(d) => d.span,
        Item::Fn(d) => d.span,
        Item::Error(span) => *span,
    }
}

// Public markers advertise the fragment's former standalone interface.
// Erase the two attribute tokens and publication keywords, preserving
// comments, literal contents, byte offsets, contracts and certification.
fn internalize(
    file: &str,
    text: &str,
    names: &mut BTreeMap<String, String>,
    target: Target,
) -> Result<String, String> {
    let at = |s: Span| location(file, text, s.start);
    let parsed = parse(text);
    if let Some(e) = parsed.errors.first() {
        return Err(format!("{}: [{}] {}", at(e.span), e.code, e.message));
    }
    let mut attributes = BTreeSet::new();
    let mut public = 0;
    for item in &parsed.ast.items {
        let (name, span, published) = match item {
            Item::Fn(f) => {
                if !f.generic_params.is_empty()
                    || f.params.iter().any(|p| {
                        p.is_project || !matches!(p.mode, ParamMode::In | ParamMode::InOut)
                    })
                {
                    return Err(format!(
                        "{}: expected concrete in or inout parameters",
                        at(f.span)
                    ));
                }
                match f.attrs.as_slice() {
                    [] => (),
                    [a] if a.name == "export_abi" && a.arg.is_none() => {
                        attributes.insert(a.span.start);
                    }
                    _ => {
                        return Err(format!(
                            "{}: only bare @export_abi is supported",
                            at(f.span)
                        ));
                    }
                }
                (&f.name, f.span, f.is_pub)
            }
            Item::Const(c) if c.attrs.is_empty() => (&c.name, c.span, c.is_pub),
            _ => {
                let span = item_span(item);
                return Err(format!(
                    "{}: expected Beam functions or plain constants",
                    at(span)
                ));
            }
        };
        declare(names, name, at(span))?;
        public += usize::from(published);
    }
    if names.is_empty() {
        return Err(format!("{file}: empty Beam fragment"));
    }
    let mut original = elaborate_k("fragment", text, &[], target.width()).0;
    checked(&original, at)?;
    let mut hidden = text.to_owned();
    let mut tokens = lex(text).into_iter().filter(|t| !t.kind.is_trivia());
    let mut blank = |span: Span| {
        let range = span.start as usize..span.end as usize;
        hidden.replace_range(range.clone(), &" ".repeat(range.len()));
    };
    while let Some(t) = tokens.next() {
        if t.kind == TokenKind::KwPub {
            public = public.checked_sub(1).ok_or("unexpected pub")?;
            blank(t.span);
        } else if attributes.remove(&t.span.start) {
            blank(t.span);
            blank(tokens.next().ok_or("missing attribute name")?.span);
        }
    }
    if !attributes.is_empty() || public != 0 {
        return Err(format!("{file}: invalid publication marker"));
    }
    let private = elaborate_k("fragment", &hidden, &[], target.width()).0;
    checked(&private, at)?;
    for f in &mut original.functions {
        f.export_abi = false;
        f.is_pub = false;
    }
    for c in &mut original.consts {
        c.is_pub = false;
    }
    if !same(&original, &private) {
        return Err(format!("{file}: fragment changed while removing exports"));
    }
    Ok(hidden)
}

pub(super) fn load(
    path: &str,
    file: &str,
    target: Target,
) -> Result<(IrModule, SourceMap), String> {
    let source = read(path)?;
    let mut names = BTreeMap::new();
    let beam = internalize(file, &read(file)?, &mut names, target)?;
    let (k, ast, mut map) =
        compact::lower_join_input(&source).map_err(|e| format!("{path}: {e}"))?;
    let here = |s: Span| {
        map.origin(s)
            .map_or_else(|| path.to_owned(), |o| format!("{path}:{}", o.line))
    };
    let mut entry = false;
    for item in ast.items {
        let (name, span) = match item {
            Item::Fn(f) if f.generic_params.is_empty() => {
                entry |= f.is_pub;
                (f.name, f.span)
            }
            Item::Const(c) => (c.name, c.span),
            Item::Record(r) => (r.name, r.span),
            Item::Sum(s) => (s.name, s.span),
            _ => {
                return Err(format!(
                    "{}: expected concrete standalone K declarations",
                    here(item_span(&item))
                ));
            }
        };
        declare(&mut names, &name, here(span))?;
    }
    let name = Path::new(path)
        .file_stem()
        .and_then(|n| n.to_str())
        .ok_or("invalid K input")?;
    let offset = (k.len() + 1) as u32;
    let m = elaborate_joined_k(name, &k, &beam, target.width());
    checked(&m, |s| {
        if s.start >= offset {
            location(file, &beam, s.start - offset)
        } else {
            here(s)
        }
    })?;
    if !entry {
        return Err(format!("{path}: expected a public K function"));
    }
    map.beam_fragment = Some((offset, file.to_owned()));
    Ok((m, map))
}

// @ref LLP 0043.039.001#resolved-arguments — compare canonical ANF
// (including call targets and writebacks) plus binding and policy details.
// This is an inspection guard, never a proof or an input to emission.
fn same(a: &IrModule, b: &IrModule) -> bool {
    a.functions.len() == b.functions.len()
        && a.functions.iter().zip(&b.functions).all(|(x, y)| {
            x.id == y.id
                && x.params == y.params
                && x.facets == y.facets
                && x.certify == y.certify
                && x.export_abi == y.export_abi
                && x.is_pub == y.is_pub
                && x.params
                    .iter()
                    .all(|p| x.locals[p.0 as usize].name == y.locals[p.0 as usize].name)
        })
        && SunfishCache::compute_normalized_ir_hash(a, &[])
            == SunfishCache::compute_normalized_ir_hash(b, &[])
}

fn view(m: &IrModule, target: Target) -> Result<String, String> {
    let text = format_source(&m.source).map_err(|e| format!("{e:?}"))?;
    for replay in [
        elaborate_k(&m.name, &text, &[], target.width()).0,
        elaborate_for_width(&m.name, &text, target.width()),
    ] {
        if replay.has_errors() || !same(m, &replay) {
            return Err(
                "formatted Beam differs from checked K. Use laser build with --join-beam directly"
                    .into(),
            );
        }
    }
    Ok(text)
}
