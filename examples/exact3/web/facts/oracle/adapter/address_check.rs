//! Build-time address sinks for credential values (LLP 1172.007.000 D5).
//! Adapter: the decisions and text are facts/address.lsrk; Rust keeps the
//! Sink rows the graph produces and the source ranges provenance owns.
use crate::facts_k::{answer, span, traced, write};
use crate::{diagnostic, plan::Plan, projection::props, provenance, visit_writes};
use exact_diag::{Diagnostic, Range};
use exact_kernel_style::PropId;
use exact_plan::{Stdlib, StrId};
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Sink {
    Route {
        action: usize,
        pc: usize,
    },
    Resource(usize),
    Mutation {
        action: usize,
        mutation: usize,
        source: StrId,
    },
    Property {
        site: usize,
        property: PropId,
    },
}

// visit_writes iterates these at compile time; the K list is the same and
// the adapter's own test below compares them.
pub(crate) const PROPERTIES: [PropId; 8] = [
    PropId::Href,
    PropId::ImageSource,
    PropId::Src,
    PropId::Poster,
    PropId::MediaArtwork,
    PropId::Action,
    PropId::HeadImage,
    PropId::HeadCanonical,
];

pub(crate) fn url_arguments(plan: &Plan) -> Result<BTreeMap<StrId, Vec<usize>>, String> {
    let mut text = Vec::new();
    let mut fetches = Vec::new();
    let mut parts = Vec::new();
    let mut most = 0;
    for f in plan.fetches.iter() {
        fetches.push(plan.source(f.source).name.0);
        fetches.extend(span(&mut text, plan.str(f.url)));
        fetches.extend([parts.len() as u32 / 2, f.params.len]);
        most = most.max(f.params.len as usize);
        for (name, _) in plan.fetch_parts(f.params) {
            parts.extend(span(&mut text, name));
        }
    }
    let mut mark = vec![0u8; most.max(1)];
    let mut dst = vec![0u32; fetches.len() / 5 * 2 + parts.len() / 2 + 1];
    let n = answer("web_url_arguments", web_facts_k::web_url_arguments(&fetches, &parts, &text, &mut mark, &mut dst));
    if n <= -2 {
        let f = (-2 - n) as usize;
        let name = plan.str(plan.source(plan.fetches[f].source).name);
        return Err(write("web_url_template_refusal", |d| web_facts_k::web_url_template_refusal(name.as_bytes(), d)));
    }
    assert!(n >= 0, "url_arguments tables are well formed");
    let words = &dst[..n as usize];
    let mut arguments = BTreeMap::new();
    let mut at = 0;
    while at < words.len() {
        let (source, count) = (words[at], words[at + 1] as usize);
        arguments.insert(StrId(source), words[at + 2..at + 2 + count].iter().map(|&p| p as usize).collect());
        at += 2 + count;
    }
    Ok(arguments)
}

pub(crate) fn carries(function: Stdlib) -> bool {
    answer("web_address_carries", web_facts_k::web_address_carries(function as u32)) == 1
}

pub(crate) fn diagnostics(
    plan: &exact_plan::Plan,
    map: &contract::SourceMap,
    app: &Path,
) -> Result<Vec<Diagnostic>, String> {
    let leaks = visit_writes::addresses(plan)?;
    let mut rows = Vec::with_capacity(leaks.len() * 4);
    for (field, sink) in &leaks {
        let (kind, mutation, source) = match *sink {
            Sink::Route { .. } => (0, 0, 0),
            Sink::Resource(_) => (1, 0, 0),
            Sink::Mutation { mutation, source, .. } => (2, mutation as u32, source.0),
            Sink::Property { .. } => (3, 0, 0),
        };
        rows.extend([*field as u32, kind, mutation, source]);
    }
    let mut keep = vec![0u32; leaks.len().max(1)];
    let kept = answer("web_address_unique", web_facts_k::web_address_unique(&rows, &mut keep));
    assert!(kept >= 0);
    let hint = write("web_address_hint", web_facts_k::web_address_hint);
    let mut findings = Vec::with_capacity(kept as usize);
    for &i in &keep[..kept as usize] {
        let (field, sink) = leaks[i as usize];
        let (sink, sink_range) = sink.describe(plan, map, app);
        let source_range = provenance::range(map, field, app).ok();
        let field = match &source_range {
            Some(at) => write("web_address_field", |d| {
                web_facts_k::web_address_field(at.file.as_bytes(), at.line as u32, at.column as u32, true, b"", false, field as u32, d)
            }),
            None => {
                let label = props::literal(&Plan::new(plan), field, PropId::AccessibilityLabel).map(|l| format!("{l:?}"));
                write("web_address_field", |d| {
                    web_facts_k::web_address_field(b"", 0, 0, false, label.as_deref().unwrap_or("").as_bytes(), label.is_some(), field as u32, d)
                })
            }
        };
        let message = write("web_address_message", |d| web_facts_k::web_address_message(field.as_bytes(), sink.as_bytes(), d));
        let mut finding = diagnostic::refusal(diagnostic::CREDENTIAL_ADDRESS, message, hint.clone());
        finding.range = sink_range;
        if let Some(range) = source_range {
            finding = finding.related(range, "The credential field is declared here.");
        }
        findings.push(finding);
    }
    Ok(findings)
}

impl Sink {
    fn describe(
        self,
        plan: &exact_plan::Plan,
        map: &contract::SourceMap,
        app: &Path,
    ) -> (String, Option<Range>) {
        let declared = |name| provenance::declared(map, name, app).ok().flatten();
        let s = |id: StrId| plan.str(id);
        let text = |kind: u32, property: u32, a: &str, b: &str, c: &str| {
            write("web_address_sink", |d| {
                web_facts_k::web_address_sink(kind, property, a.as_bytes(), b.as_bytes(), c.as_bytes(), d)
            })
        };
        match self {
            Self::Route { action, pc } => {
                let name = s(plan.actions[action].name);
                (
                    text(0, 0, name, "", ""),
                    provenance::write(map, action, pc, app).or_else(|| declared(name)),
                )
            }
            Self::Resource(id) => {
                let row = &plan.resources[id];
                let name = s(row.name);
                (text(1, 0, name, s(row.source), ""), declared(name))
            }
            Self::Mutation {
                action,
                mutation,
                source,
            } => {
                let action = s(plan.actions[action].name);
                let name = s(plan.mutations[mutation].name);
                (
                    text(2, 0, name, s(source), action),
                    declared(name).or_else(|| declared(action)),
                )
            }
            Self::Property { site, property } => (
                text(3, property as u32, "", "", ""),
                provenance::range(map, site, app).ok(),
            ),
        }
    }
}

#[cfg(test)]
#[test]
fn facts_k_lists_the_same_address_properties() {
    for (i, p) in PROPERTIES.iter().enumerate() {
        assert_eq!(web_facts_k::web_address_property(i as u32).unwrap(), *p as u32);
    }
    assert_eq!(web_facts_k::web_address_property(8).unwrap(), u32::MAX);
    traced("web_address_property");
}
