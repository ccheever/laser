//! Dynamic Pilot coverage is evidence for each obligation, never a universal claim.
use super::{Goal, Json};
use crate::{commands::Compilation, query_support as q};
use std::collections::BTreeSet;

pub(super) fn coverage(
    c: &Compilation,
    g: &Goal,
    reports: &[laser_pilot::TestReport],
    dependencies: Option<&[laser_sema::DefId]>,
) -> (bool, Json) {
    let tables = c.tables.as_ref().unwrap();
    let property = g.kind == "property";
    let owner = q::items(c).into_iter().find(|(_, item)| {
        if property {
            return false;
        }
        item.span.file == g.span.file
            && item.span.start <= g.span.start
            && g.span.end <= item.span.end
    });
    let def = owner
        .as_ref()
        .and_then(|(_, item)| q::definition(tables, item));
    let mut back_edge = None;
    if matches!(
        g.kind.as_str(),
        "invariant-preservation" | "decreases-strict" | "termination"
    ) {
        if let Some((_, item)) = &owner {
            q::body(
                item,
                &mut |e| {
                    use laser_syntax::ast::ExprKind;
                    let body = match &e.kind {
                        ExprKind::While { spec, body, .. } | ExprKind::For { spec, body, .. }
                            if e.span == g.span
                                || spec.decreases.as_ref().is_some_and(|m| m.span == g.span) =>
                        {
                            Some(body)
                        }
                        ExprKind::Loop { body, .. } if e.span == g.span => Some(body),
                        _ => None,
                    };
                    if let Some(body) = body {
                        back_edge = Some(body.span);
                    }
                },
                &mut |_| {},
            );
        }
    }
    let site_tests = reports
        .iter()
        .filter(|p| {
            if property {
                return dependencies.is_some_and(|ds| {
                    !ds.is_empty() && ds.iter().any(|d| p.executed_functions.contains(d))
                });
            }
            if let Some(span) = back_edge {
                return p.loop_back_edges.contains(&span);
            }
            if matches!(g.kind.as_str(), "trap-site" | "access-site") {
                return p.performed_sites.contains(&g.span);
            }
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
    let mut pending = if property {
        dependencies.unwrap_or(&[]).to_vec()
    } else {
        def.into_iter().collect::<Vec<_>>()
    };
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
    record.set(
        "basis",
        if property {
            "goal-dependencies"
        } else if back_edge.is_some() {
            "loop-back-edge"
        } else if matches!(g.kind.as_str(), "trap-site" | "access-site") {
            "performed-operation"
        } else {
            "entered-site"
        },
    );
    record.set("scope", "Pilot coverage of the obligation and its static source callees; input and path coverage remain partial");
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
            let (covered, detail) = coverage(&c, g, &reports, None);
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
    #[test]
    fn round2_early_exits_and_zero_trips_are_uncovered() {
        let mut skipped_operations = 0;
        let mut zero_trip_goals = 0;
        for name in ["c1", "c2", "c3", "c4"] {
            let path =
                crate::lean::project().join(format!("corpus/verify_round2/{name}/{name}.lsr"));
            let c = crate::lean::load(path.to_str().unwrap()).unwrap();
            assert_eq!(c.errors(), 0);
            let reports = crate::test_support::reports(&c, None, None);
            for g in super::super::goals::collect(&c) {
                let source = c.inputs.sources.get(g.span.file).slice(g.span);
                let (covered, record) = coverage(&c, &g, &reports, None);
                if g.kind == "trap-site"
                    && (source.starts_with("(a as size) +")
                        || source.contains("return 7")
                        || source.contains("o?")
                        || source.contains("break"))
                    && record.get("basis").and_then(Json::as_str) == Some("performed-operation")
                {
                    assert!(!covered, "{name}/{}: {source}", g.item);
                    skipped_operations += 1;
                }
                if ["loop0", "a", "b"].contains(&g.item.as_str())
                    && matches!(
                        g.kind.as_str(),
                        "invariant-preservation" | "decreases-strict" | "termination"
                    )
                {
                    assert!(!covered, "{name}/{} {}", g.item, g.kind);
                    assert_eq!(
                        record.get("basis").and_then(Json::as_str),
                        Some("loop-back-edge")
                    );
                    zero_trip_goals += 1;
                }
            }
        }
        assert!(
            skipped_operations >= 8 && zero_trip_goals >= 7,
            "{skipped_operations}/{zero_trip_goals}"
        );
    }

    #[test]
    fn round2_completed_operations_and_back_edges_are_covered() {
        let c = crate::lean::load(
            crate::lean::project()
                .join("corpus/verify_round2/performed.lsr")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(c.errors(), 0);
        let reports = crate::test_support::reports(&c, None, None);
        let mut loop_goals = 0;
        let mut skipped_sites = 0;
        for g in super::super::goals::collect(&c) {
            let (covered, _) = coverage(&c, &g, &reports, None);
            if g.item == "completed"
                && matches!(
                    g.kind.as_str(),
                    "invariant-preservation" | "decreases-strict" | "termination"
                )
            {
                assert!(covered, "{}", g.kind);
                loop_goals += 1;
            }
            if ["skipped", "skipped_index"].contains(&g.item.as_str())
                && matches!(g.kind.as_str(), "trap-site" | "access-site")
                && c.inputs
                    .sources
                    .get(g.span.file)
                    .slice(g.span)
                    .contains("return")
            {
                assert!(!covered);
                skipped_sites += 1;
            }
        }
        assert!(loop_goals >= 3 && skipped_sites >= 2);
    }

    #[test]
    fn round2_property_coverage_uses_dependencies_and_static_callees() {
        let c = crate::lean::load(
            crate::lean::project()
                .join("corpus/verify_round2/p3")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let reports = crate::test_support::reports(&c, None, None);
        let gs = super::super::goals::sidecars(
            &c,
            &crate::lean::project().join("corpus/verify_round2/p3"),
        )
        .unwrap();
        let t = c.tables.as_ref().unwrap();
        let find =
            |name| laser_sema::DefId(t.defs.iter().position(|d| d.name == name).unwrap() as u32);
        for deps in [None, Some(vec![find("never")]), Some(vec![find("maybe")])] {
            let (covered, record) = coverage(&c, &gs[0], &reports, deps.as_deref());
            assert!(!covered);
            assert_eq!(record.get("source_function"), Some(&Json::Null));
            if deps.is_some() {
                assert!(
                    record
                        .get("unexecuted_functions")
                        .unwrap()
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|v| v.as_str() == Some("never"))
                );
            }
        }
        let key = crate::lean::load(
            crate::lean::project()
                .join("../examples/key_encoder")
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let reports = crate::test_support::reports(&key, None, None);
        let gs = super::super::goals::sidecars(
            &key,
            &crate::lean::project().join("../examples/key_encoder"),
        )
        .unwrap();
        let ids = key
            .tables
            .as_ref()
            .unwrap()
            .defs
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                ["encode", "decode"].contains(&d.name.as_str())
                    && d.kind == laser_sema::DefKind::Fn
                    && d.span.is_some()
            })
            .map(|(i, _)| laser_sema::DefId(i as u32))
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 2);
        assert!(coverage(&key, &gs[0], &reports, Some(&ids)).0);
    }
}
