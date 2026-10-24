//! @ref LLP 0001.003#25-item-states-and-holes — scoped evidence survives unrelated errors
use crate::commands::Compilation;
use laser_pilot::{TestReport, session::Session};
use laser_sema::{ItemState, Res};
use laser_syntax::ast::ItemKind;

pub(crate) fn reports(
    c: &Compilation,
    filter: Option<&str>,
    session: Option<&Session>,
) -> Vec<TestReport> {
    reports_with_ghost(c, filter, session, false)
}
pub(crate) fn reports_with_ghost(
    c: &Compilation,
    filter: Option<&str>,
    session: Option<&Session>,
    ghost: bool,
) -> Vec<TestReport> {
    let Some(tables) = &c.tables else {
        return vec![];
    };
    let mut files = c.files.clone();
    for file in &mut files {
        file.items.retain(|item| match &item.kind {
            ItemKind::Test(test) => {
                (!test.is_property || ghost)
                    && filter.is_none_or(|f| test.name.contains(f))
                    && incomplete(c, item).is_none()
                    && matches!(tables.res(item.id), Some(Res::Def(_)))
            }
            _ => true,
        });
    }
    let mut executed = match session {
        Some(s) => s.test_reports(&files, tables, None),
        None => laser_pilot::run_tests_with_ghost(&files, tables, None, ghost),
    }
    .into_iter();
    let mut reports = Vec::new();
    for file in &c.files {
        for item in &file.items {
            let ItemKind::Test(test) = &item.kind else {
                continue;
            };
            if (test.is_property && !ghost) || filter.is_some_and(|f| !test.name.contains(f)) {
                continue;
            }
            if let Some(report) = incomplete(c, item) {
                reports.push(report);
            } else if matches!(tables.res(item.id), Some(Res::Def(_))) {
                reports.push(executed.next().expect("selected checked test"));
            }
        }
    }
    reports
}
/// The report for a test whose closure holds a syntax error or an item that
/// is not complete, which no executor runs.
pub(crate) fn incomplete(c: &Compilation, item: &laser_syntax::ast::Item) -> Option<TestReport> {
    let tables = c.tables.as_ref()?;
    let ItemKind::Test(test) = &item.kind else {
        return None;
    };
    let def = match tables.res(item.id) {
        Some(Res::Def(d)) => Some(d),
        _ => None,
    };
    let state = def.and_then(|d| tables.item_states.get(&d).copied().or(tables.def(d).state));
    let syntax_error = c.parse_diags.items.iter().any(|d| {
        d.severity == laser_core::Severity::Error
            && d.span.file == item.span.file
            && d.span.start >= item.span.start
            && d.span.start < item.span.end
    });
    (syntax_error || state != Some(ItemState::Complete)).then(|| TestReport {
        name: test.name.clone(),
        def,
        status: "incomplete".into(),
        message: Some(
            "test closure contains an invalid or incomplete item; see diagnostics".into(),
        ),
        span: Some(item.span),
        assertion_values: None,
        failing_conjunct: None,
        false_conjuncts: Vec::new(),
        performed_sites: Default::default(),
        loop_back_edges: Default::default(),
        result: None,
        executed_sites: Default::default(),
        executed_functions: Default::default(),
        trace: vec![],
    })
}

/// [inferred] Declared claims in a checked test closure, with no proof inference.
/// @ref LLP 0002.000#p3-the-specification-is-what-humans-already-review-it-is-short-and-it-can-say-what-a-proof-needs
pub(crate) fn claims(
    c: &Compilation,
    def: Option<laser_sema::DefId>,
    ghost: bool,
) -> Option<laser_core::Json> {
    let tables = c.tables.as_ref()?;
    let test = def?;
    let mut pending = vec![test];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(d) = pending.pop() {
        if seen.insert(d) {
            pending.extend(tables.calls.get(&d).into_iter().flatten().copied());
            if ghost {
                pending.extend(tables.ghost_calls.get(&d).into_iter().flatten().copied());
            }
        }
    }
    let items = seen
        .into_iter()
        .filter(|d| tables.trap_free.contains(d))
        .map(|d| {
            let mut item = laser_core::Json::object();
            item.set("item", tables.def(d).name.as_str());
            item.set("trap_free", "asserted");
            item
        })
        .collect::<Vec<_>>();
    (!items.is_empty()).then_some(laser_core::Json::Array(items))
}
