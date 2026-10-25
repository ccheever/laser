// @ref LLP 0002.003#4-sequence-gates-and-cost — execute directed source assertions through the producer too
use super::*;

pub(super) const SCALAR_TEST: &str = "directed: scalar widths and guarded operations";

/// A separate root keeps test assertions out of the frozen lexer call closure.
/// Host allocation stays in the Laser test; the borrowed empty input is setup.
pub(super) fn modules(c: &Compilation) -> Result<BTreeMap<String, String>, String> {
    let checked = fragment::check(&c.files, c.tables.as_ref().unwrap(), "directed_scalars")
        .map_err(|d| format!("directed fragment refusal: {d:?}"))?;
    let snapshot = checked
        .print(
            &c.inputs.sources,
            fragment::Provenance {
                source: &source_revision(c),
                semantics: &fingerprint(&[
                    "FragmentV1.lean",
                    "FragmentV1Exec.lean",
                    "FragmentV1Check.lean",
                ])?,
                relation: &fingerprint(&["FragmentV1Relation.lean"])?,
            },
        )
        .map_err(|d| format!("directed fragment extraction: {d:?}"))?;
    Ok(snapshot
        .modules
        .into_iter()
        .map(|(name, text)| {
            (
                format!("D{name}"),
                text.replace("import F", "import DF")
                    .replace("namespace LaserFragment", "namespace DirectedFragment")
                    .replace("end LaserFragment", "end DirectedFragment"),
            )
        })
        .collect())
}
