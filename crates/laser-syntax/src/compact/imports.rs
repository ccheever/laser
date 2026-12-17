//! @ref LLP 0034.004#native-k-modules — recognize K imports before choosing
//! a project loader. Never resolve a K spelling through the Beam filesystem.
use super::{Result, SourceMap, TokenKind, expressions, lex, lines, translate};
use std::collections::BTreeSet;

pub fn module_name(stem: &str) -> bool {
    expressions::name(stem) && !stem.starts_with("__") && !stem.eq_ignore_ascii_case("laser_rt")
}

pub(super) fn sibling(file: &str) -> Option<&str> {
    file.strip_prefix('"')?
        .strip_suffix(".lsrk\"")
        .filter(|s| module_name(s))
}

// @ref LLP 0043.009#one-checked-function — route even unknown std:
// names through native validation, never through script discovery.
pub const BUNDLED_FMT: &str = "std.fmt_bytes";

fn native(file: &str) -> bool {
    file.ends_with(".lsrk\"") || file.starts_with("\"std:")
}

pub(super) fn dependency(file: &str) -> Option<&str> {
    match file {
        "\"std:fmt_bytes\"" => Some(BUNDLED_FMT),
        _ => sibling(file),
    }
}

pub fn has_native_import(src: &str) -> bool {
    let Some(head) = src
        .lines()
        .map(str::trim_start)
        .find(|s| !s.is_empty() && !s.starts_with("//"))
    else {
        return false;
    };
    let mut words = lex(head)
        .into_iter()
        .filter(|t| t.kind != TokenKind::Whitespace)
        .map(|t| t.text(head));
    words.next() == Some("from") && words.next().is_some_and(native)
}

pub struct NativeModule {
    pub beam: String,
    pub ast: crate::FileAst,
    pub map: SourceMap,
}

/// Only the native graph loader and formatter admit these edges. Keep the
/// original rows in the map, including comments and repeated imports.
pub(super) fn native_rows(src: &str) -> Result<Vec<super::Line<'_>>> {
    let mut rows = import_rows(src)?;
    expressions::prepare_calls(&mut rows)?;
    Ok(rows)
}

// @ref LLP 0043.041.000#header — a host entry removes operation
// declarations after import validation, before preparing ordinary calls.
pub(super) fn import_rows(src: &str) -> Result<Vec<super::Line<'_>>> {
    let rows = lines(src)?;
    let mut declarations = false;
    let mut symbols = BTreeSet::new();
    for row in rows.iter().filter(|r| !r.tokens.is_empty()) {
        let fail = |msg: &str| format!("K line {}: {msg}", row.number);
        if row.tokens[0] != "from" || row.depth > 0 {
            declarations = true;
            continue;
        }
        if declarations {
            return Err(fail("place native imports before all declarations"));
        }
        let ["from", file, "import", names @ ..] = row.tokens.as_slice() else {
            return Err(fail("expected from \"module.lsrk\" import function"));
        };
        if dependency(file).is_none() {
            if file.starts_with("\"std:") {
                return Err(fail("unknown bundled K module. Expected \"std:fmt_bytes\""));
            }
            return Err(fail(
                "expected a sibling .lsrk filename. Native K modules cannot import scripts",
            ));
        }
        imported_names(names, &mut symbols).map_err(|e| fail(&e))?;
    }
    Ok(rows)
}

pub fn lower_native_module(src: &str) -> Result<NativeModule> {
    native_input(src, false).map(|(module, _)| module)
}

// @ref LLP 0049.009.001#binding — keep the alternatives from the
// same translation as the imported signatures and portable bodies.
pub fn lower_native_selection(src: &str) -> Result<(NativeModule, Vec<super::AsmVariant>)> {
    native_input(src, true)
}

fn native_input(src: &str, selection: bool) -> Result<(NativeModule, Vec<super::AsmVariant>)> {
    let rows = native_rows(src)?;
    if selection && rows.iter().any(|r| r.tokens.first() == Some(&"owner")) {
        return Err("--prove-asm excludes owners".into());
    }
    let mut map = SourceMap::new(src, &rows);
    let (beam, variants) = translate(rows, &mut map)?;
    if !selection && !variants.is_empty() {
        return Err(
            "native K projects require portable bodies. Use a single file for --asm".into(),
        );
    }
    Ok((NativeModule {
        beam: beam.text,
        ast: beam.ast,
        map,
    }, variants))
}

// @ref LLP 0034.002#mixed-imports-in-k-callers — the entry chooses one
// script interface. Native providers still use lower_native_module alone.
pub struct ImportRow<'a> {
    pub file: &'a str,
    pub names: Vec<&'a str>,
    pub line: usize,
}

pub struct ScriptHeader<'a> {
    pub script: ImportRow<'a>,
    pub native: Vec<ImportRow<'a>>,
    pub body: &'a str,
    source: &'a str,
    last: usize,
}

/// Classify just the leading declarations. Leave pure native files to the
/// native parser, including when their body has unrelated syntax errors.
pub fn script_header(src: &str) -> Result<Option<ScriptHeader<'_>>> {
    let mut offset = 0;
    let mut end = 0;
    let mut script = false;
    for raw in src.split_inclusive('\n') {
        offset += raw.len();
        let head = raw.trim_start();
        if head.is_empty() || head.starts_with("//") {
            continue;
        }
        if !head.starts_with("from") {
            break;
        }
        let mut words = lex(head)
            .into_iter()
            .filter(|t| t.kind != TokenKind::Whitespace);
        if !words.next().is_some_and(|t| t.text(head) == "from") {
            break;
        }
        end = offset;
        script |= !words.next().is_some_and(|t| native(t.text(head)));
    }
    if !script {
        return Ok(None);
    }
    let mut symbols = BTreeSet::new();
    let mut native = Vec::new();
    let mut ts = None;
    let rows = lines(&src[..end])?;
    for row in rows.iter().filter(|r| !r.tokens.is_empty()) {
        let fail = |msg: &str| format!("K line {}: {msg}", row.number);
        let ["from", file, "import", names @ ..] = row.tokens.as_slice() else {
            return Err(fail("expected from \"sibling\" import function"));
        };
        if row.depth != 0 {
            return Err(fail("imports must be top level"));
        }
        let quoted = file
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or_else(|| fail("expected a quoted sibling filename"))?;
        let names = imported_names(names, &mut symbols).map_err(|e| {
            if quoted.ends_with(".ts") {
                fail(&format!("expected a unique TypeScript import, {e}"))
            } else {
                fail(&e)
            }
        })?;
        let decl = ImportRow {
            file: quoted,
            line: row.number,
            names,
        };
        if sibling(file).is_some() {
            native.push(decl);
        } else if !quoted.ends_with(".ts") {
            return Err(fail("expected a sibling .lsrk or .ts filename"));
        } else if ts.replace(decl).is_some() {
            return Err(fail("expected one TypeScript import"));
        }
    }
    if end == src.len() {
        return Err("missing K app body".into());
    }
    Ok(Some(ScriptHeader {
        script: ts.ok_or("missing TypeScript import")?,
        native,
        body: &src[end..],
        source: src,
        last: rows.len(),
    }))
}

impl ScriptHeader<'_> {
    /// The import list was resolved separately. Retain the actual rows and
    /// original source coordinates, including UTF-8 comments and CRLF.
    pub fn lower_body(&self) -> Result<(String, SourceMap)> {
        let mut rows = lines(self.source)?;
        for row in rows.iter_mut().take(self.last) {
            row.tokens.clear();
        }
        if let Some(r) = rows
            .iter()
            .find(|r| r.depth == 0 && r.tokens.first() == Some(&"from"))
        {
            return Err(format!(
                "K line {}: place imports before all declarations",
                r.number
            ));
        }
        expressions::prepare_calls(&mut rows)?;
        let mut map = SourceMap::new(self.source, &rows);
        let (beam, variants) = translate(rows, &mut map)?;
        if !variants.is_empty() {
            return Err("bridge requires portable K bodies".into());
        }
        Ok((beam.text, map))
    }
}

fn imported_names<'a>(names: &[&'a str], symbols: &mut BTreeSet<&'a str>) -> Result<Vec<&'a str>> {
    if names.len() % 2 == 0 {
        return Err("expected a comma-separated list of public functions".into());
    }
    for (i, &word) in names.iter().enumerate() {
        if i % 2 == 1 {
            if word != "," {
                return Err("expected a comma between imported functions".into());
            }
        } else if !expressions::name(word) || word.starts_with("__") || !symbols.insert(word) {
            return Err(format!("invalid or duplicate imported name `{word}`"));
        }
    }
    Ok(names.iter().step_by(2).copied().collect())
}
