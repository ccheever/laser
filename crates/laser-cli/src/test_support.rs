//! @ref LLP 0001.003#25-item-states-and-holes — scoped evidence survives unrelated errors
use crate::commands::Compilation;
use laser_pilot::{TestReport, session::Session};
use laser_sema::{DefId, ItemState, Res};
use laser_syntax::ast::{File, ItemKind};

pub(crate) fn reports(
    c: &Compilation,
    filter: Option<&str>,
    session: Option<&Session>,
) -> Vec<TestReport> {
    let Some(tables) = &c.tables else {
        return vec![];
    };
    let mut reports = Vec::new();
    for file in &c.files {
        for item in &file.items {
            let ItemKind::Test(test) = &item.kind else {
                continue;
            };
            if filter.is_some_and(|f| !test.name.contains(f)) {
                continue;
            }
            let def = match tables.res(item.id) {
                Some(Res::Def(d)) => Some(d),
                _ => None,
            };
            let state =
                def.and_then(|d| tables.item_states.get(&d).copied().or(tables.def(d).state));
            let syntax_error = c.parse_diags.items.iter().any(|d| {
                d.severity == laser_core::Severity::Error
                    && d.span.file == item.span.file
                    && d.span.start >= item.span.start
                    && d.span.start < item.span.end
            });
            if syntax_error || state != Some(ItemState::Complete) {
                reports.push(TestReport {
                    name: test.name.clone(),
                    status: "incomplete".into(),
                    message: Some(
                        "test closure contains an invalid or incomplete item; see diagnostics"
                            .into(),
                    ),
                    span: Some(item.span),
                    trace: vec![],
                });
                continue;
            }
            let files = only_test(&c.files, def.unwrap(), tables);
            reports.extend(match session {
                Some(s) => s.test_reports(&files, tables, None),
                None => laser_pilot::run_tests(&files, tables, None),
            });
        }
    }
    reports
}
fn only_test(files: &[File], selected: DefId, tables: &laser_sema::Tables) -> Vec<File> {
    let mut files = files.to_vec();
    for file in &mut files {
        file.items.retain(|item| {
            !matches!(item.kind, ItemKind::Test(_))
                || tables.res(item.id) == Some(Res::Def(selected))
        });
    }
    files
}
