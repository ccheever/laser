//! Dynamic Pilot coverage is evidence for each obligation, never a universal claim.
use super::{Goal, Json};
use crate::{commands::Compilation, query_support as q};
use std::collections::BTreeSet;

pub(super) fn coverage(
    c: &Compilation,
    g: &Goal,
    reports: &[laser_pilot::TestReport],
) -> (bool, Json) {
    let tables = c.tables.as_ref().unwrap();
    let owner = q::items(c).into_iter().find(|(_, item)| {
        item.span.file == g.span.file
            && item.span.start <= g.span.start
            && g.span.end <= item.span.end
    });
    let def = owner
        .as_ref()
        .and_then(|(_, item)| q::definition(tables, item));
    let site_tests = reports
        .iter()
        .filter(|p| {
            p.executed_sites.contains(&g.span)
                || owner.as_ref().is_some_and(|(_, item)| {
                    item.span == g.span && def.is_some_and(|d| p.executed_functions.contains(&d))
                })
        })
        .map(|p| Json::from(p.name.as_str()))
        .collect::<Vec<_>>();
    let executed = reports
        .iter()
        .flat_map(|p| p.executed_functions.iter().copied())
        .collect::<BTreeSet<_>>();
    let mut pending = def.into_iter().collect::<Vec<_>>();
    let mut seen = BTreeSet::new();
    let mut missing = Vec::new();
    while let Some(d) = pending.pop() {
        if !seen.insert(d) {
            continue;
        }
        if tables.def(d).span.is_some() && !executed.contains(&d) {
            missing.push(Json::from(tables.def(d).name.as_str()));
        }
        pending.extend(
            tables
                .calls
                .get(&d)
                .into_iter()
                .flatten()
                .copied()
                .filter(|d| {
                    tables.def(*d).span.is_some() && tables.def(*d).kind == laser_sema::DefKind::Fn
                }),
        );
    }
    let covered = !site_tests.is_empty() && missing.is_empty();
    let mut record = Json::object();
    record.set("site_executed", !site_tests.is_empty());
    record.set(
        "source_function",
        def.map(|d| Json::from(tables.def(d).name.as_str()))
            .unwrap_or(Json::Null),
    );
    record.set("status", if covered { "covered" } else { "uncovered" });
    record.set("tests", Json::Array(site_tests));
    record.set("unexecuted_functions", Json::Array(missing));
    record.set("scope", "Pilot entered this source site and its containing function's source callees; input and path coverage remain partial");
    (covered, record)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_is_per_site_and_includes_uncalled_callees() {
        let path = crate::lean::project().join("corpus/obligation_coverage.lsr");
        let c = crate::lean::load(path.to_str().unwrap()).unwrap();
        let reports = crate::test_support::reports(&c, None, None);
        let goals = super::super::goals::collect(&c);
        let mut uncovered_branch = false;
        let mut uncovered_callee = false;
        let mut covered_test = false;
        for g in &goals {
            let (covered, detail) = coverage(&c, g, &reports);
            if g.item == "never_called" {
                assert!(!covered);
            }
            if g.item == "branch" && c.inputs.sources.get(g.span.file).slice(g.span) == "7 - n" {
                assert!(!covered);
                uncovered_branch = true;
            }
            if g.item == "has_uncalled_callee" && g.kind == "no_trap_from" {
                assert!(!covered);
                assert!(
                    detail
                        .get("unexecuted_functions")
                        .unwrap()
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|n| n.as_str() == Some("never_called"))
                );
                uncovered_callee = true;
            }
            if g.kind == "test-case" && g.item == "scalar" {
                assert!(covered);
                covered_test = true;
            }
        }
        assert!(uncovered_branch && uncovered_callee && covered_test);
    }
}
