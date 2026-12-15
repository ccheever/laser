// Local dictionaries for the lead's six-word diagnostic record. Message,
// default span and empty related list each occupy slot zero in their lease.
use crate::CompileError;
use std::path::Path;

pub(crate) fn error(row: [u32; 6], message: String, files: &[&Path]) -> CompileError {
    const PHASES: &[&str] = &["cli", "app", "analyze", "bake"];
    const IDS: &[&str] = &[
        "contract-output-write",
        "app-identity",
        "app-manifest",
        "quick-actions-root",
        "search-index-root",
        "purchases-catalog",
        "intents-tool",
        "intents-door",
        "intents-destroys-door",
        "intents-web-description",
        "intents-web-name",
        "intents-face-type",
        "analyze-surface-declaration",
        "bake-surface-record",
    ];
    assert_eq!((row[2], row[3], row[5]), (0, 0, 0));
    CompileError {
        pass: PHASES[row[0] as usize],
        id: IDS[row[1] as usize].into(),
        message,
        span: Default::default(),
        file: (row[4] != u32::MAX).then(|| files[row[4] as usize].into()),
        related: Box::new([]),
    }
}
