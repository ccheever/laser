//! Seven facets are presentation until the checker proves their completeness.
//! @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — never use this hash as a cache key
use crate::{
    commands::Compilation,
    output::{Output, record},
    query_support as q,
};
use laser_core::{Json, sha256::Sha256};
use laser_syntax::ast::*;

pub(crate) fn execute(kind: &str, subject: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let fallback = (kind == "expand")
        .then(|| subject.strip_suffix(".of"))
        .flatten();
    let (c, selection) = q::load_preferred_subject(subject, fallback)?;
    let (name, item) = q::select(&c, &selection)?;
    if kind == "expand" {
        return expand(&c, &name, item, out);
    }
    let mut r = record("query", &c.inputs.revision);
    r.set("query", kind);
    r.set("name", name);
    r.set(
        "id",
        q::identity(item).map(Json::from).unwrap_or(Json::Null),
    );
    r.set("state", q::state(&c, item));
    r.set("facets", facets(&c, item));
    r.set("summary_hash", summary_hash(&c, item));
    r.set("summary_status", summary_status(&c, item));
    r.set("hash_use", "presentation");
    r.set(
        "diagnostics",
        Json::Array(
            c.parse_diags
                .items
                .iter()
                .chain(&c.check_diags.items)
                .filter(|d| q::contains(item.span, d.span))
                .map(|d| d.to_json(&c.inputs.sources, &c.inputs.revision))
                .collect(),
        ),
    );
    out.emit(r);
    Ok(i32::from(c.errors() != 0))
}
fn expand(c: &Compilation, name: &str, item: &Item, out: &mut Output<'_>) -> Result<i32, String> {
    let sources = c
        .tables
        .as_ref()
        .and_then(|t| t.expansions.get(&q::definition(t, item)?));
    let mut r = record("query", &c.inputs.revision);
    r.set("query", "expand");
    r.set("name", name);
    r.set("status", q::state(c, item));
    r.set(
        "items",
        Json::Array(
            sources
                .into_iter()
                .flatten()
                .map(|source| {
                    let mut item = Json::object();
                    item.set("source", source.clone());
                    item
                })
                .collect(),
        ),
    );
    c.diagnostics(out);
    out.emit(r);
    Ok(i32::from(c.errors() != 0))
}
fn summary<'a>(
    c: &'a Compilation,
    item: &Item,
) -> Option<&'a laser_sema::tables::InterfaceSummary> {
    let t = c.tables.as_ref()?;
    t.summaries.get(&q::definition(t, item)?)
}
pub(crate) fn summary_status(c: &Compilation, item: &Item) -> &'static str {
    if summary(c, item).is_some() {
        "complete"
    } else {
        "unknown"
    }
}
pub(crate) fn facets(c: &Compilation, item: &Item) -> Json {
    let mut result = Json::object();
    if let Some(summary) = summary(c, item) {
        for (name, value) in summary.facets() {
            result.set(name, value);
        }
    }
    result
}
pub(crate) fn summary_hash(c: &Compilation, item: &Item) -> Json {
    let Some(summary) = summary(c, item) else {
        return Json::Null;
    };
    let mut hash = Sha256::new();
    hash.update(summary.canonical().as_bytes());
    Json::from(format!("sha256:{}", hash.finish_hex()))
}
pub(crate) fn footprint(c: &Compilation, item: &Item) -> Json {
    let fact = c
        .tables
        .as_ref()
        .and_then(|t| t.footprints.get(&q::definition(t, item)?));
    match fact {
        Some(f) if !f.unknown => {
            Json::Array(f.capabilities.iter().cloned().map(Json::from).collect())
        }
        _ => Json::from("unknown"),
    }
}
pub(crate) fn footprints(c: &Compilation) -> Vec<Json> {
    q::items(c)
        .into_iter()
        .filter(|(_, i)| i.is_pub)
        .map(|(name, item)| {
            let mut r = Json::object();
            r.set("name", name);
            r.set("footprint", footprint(c, item));
            r.set(
                "origin",
                if c.tables.as_ref().is_some_and(|t| {
                    q::definition(t, item).is_some_and(|d| t.footprints.contains_key(&d))
                }) {
                    "checker"
                } else {
                    "unknown"
                },
            );
            r
        })
        .collect()
}
pub(crate) fn purity(c: &Compilation, item: &Item) -> Option<bool> {
    let t = c.tables.as_ref()?;
    t.purity.get(&q::definition(t, item)?).copied()
}
