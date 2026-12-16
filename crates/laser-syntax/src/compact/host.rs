//! @ref LLP 0043.034.000#resolution — only the host entry point
//! consumes these declarations. There is no executable fallback body.
use super::{NativeModule, Result, SourceMap, expressions as ex, imports, translate};
use crate::{TokenKind, lex};

#[derive(Debug, PartialEq, Eq)]
pub struct HostOperation {
    pub name: String,
    pub args: Vec<(String, String)>,
    pub result: String,
}

pub fn has_host(source: &str) -> bool {
    source.lines().any(|s| {
        let s = s.trim_start();
        if !s.starts_with("extern") {
            return false;
        }
        let mut kinds = lex(s)
            .into_iter()
            .map(|t| t.kind)
            .filter(|k| !k.is_trivia());
        kinds.next() == Some(TokenKind::KwExtern) && kinds.next() == Some(TokenKind::KwFn)
    })
}

fn identifier(s: &str) -> bool {
    ex::name(s) && s != "_" && lex(s)[0].kind == TokenKind::Ident
}

fn operation(t: &[&str]) -> Result<HostOperation> {
    let ["extern", "fn", name, "(", args @ .., ")", "->", result] = t else {
        return Err("use extern fn operation(inputs) -> scalar without a body".into());
    };
    if !identifier(name) {
        return Err(format!("invalid host operation name {name}"));
    }
    let mut fields = vec![];
    for p in ex::parameters(args)? {
        // @ref LLP 0043.037.000#calls — preserve the complete input
        // shape for ordinary argument checking and target selection.
        let ty = match p.ty {
            [ty] => *ty,
            ["Slice", "[", "u8", "]"] => "Slice[u8]",
            ["Slice", "[", "u32", "]"] => "Slice[u32]",
            _ => return Err("expected a scalar, Slice[u8] or Slice[u32] host input".into()),
        };
        if p.edit || !identifier(p.name) || fields.iter().any(|(n, _)| n == p.name) {
            return Err(format!(
                "expected a distinct read-only input, found {}",
                p.name
            ));
        }
        fields.push((p.name.to_owned(), ty.to_owned()));
    }
    Ok(HostOperation {
        name: (*name).into(),
        args: fields,
        result: (*result).into(),
    })
}

pub fn lower_host(source: &str) -> Result<(String, Vec<HostOperation>, SourceMap)> {
    let (module, ops) = native_host(source)?;
    if module
        .ast
        .items
        .iter()
        .any(|item| matches!(item, crate::Item::Use(_)))
    {
        return Err("host imports require the native graph loader".into());
    }
    Ok((
        module.beam,
        ops.into_iter().map(|(_, op)| op).collect(),
        module.map,
    ))
}

// @ref LLP 0043.041.000#header-checks — validate the import prefix
// first. Keep the original rows for line mapping and operation order.
pub fn native_host(source: &str) -> Result<(NativeModule, Vec<(usize, HostOperation)>)> {
    let mut input = imports::import_rows(source)?;
    let mut ops = vec![];
    let mut body = false;
    for row in &mut input {
        let Some(first) = row.tokens.first() else {
            continue;
        };
        let error = |s: &str| format!("K line {}: {s}", row.number);
        if let ["from", file, ..] = row.tokens.as_slice()
            && row.depth == 0
        {
            if imports::sibling(file).is_none() {
                return Err(error("host imports require sibling public records"));
            }
            continue;
        }
        if *first == "extern" {
            if body || row.depth != 0 {
                return Err(error(
                    "put host declarations before definitions at the top level",
                ));
            }
            ops.push((row.number, operation(&row.tokens).map_err(|s| error(&s))?));
            row.tokens.clear();
        } else {
            if row.depth == 0 && *first == "owner" {
                return Err(error("a host unit cannot define an owner"));
            }
            body = true;
        }
    }
    if ops.is_empty() {
        return Err("expected at least one extern fn declaration".into());
    }
    ex::prepare_calls(&mut input)?;
    let mut map = SourceMap::new(source, &input);
    let (beam, variants) = translate(input, &mut map)?;
    if !variants.is_empty() {
        return Err("host operations require portable K bodies".into());
    }
    Ok((
        NativeModule {
            beam: beam.text,
            ast: beam.ast,
            map,
        },
        ops,
    ))
}
