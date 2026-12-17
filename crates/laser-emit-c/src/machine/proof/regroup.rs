//! @ref LLP 0049.012.006#revision — one optional replay within
//! the same time budget. Diagnostics only choose a proof strategy.
use super::{BTreeMap, BTreeSet, Path, STANDARD};

const SOLVE: &str =
    "  all_goals intros\n  all_goals repeat' apply And.intro\n  all_goals try ac_rfl\n";
const DIAGNOSTIC: &str = ":12: error: `simp` made no progress";

// Only the pinned Lean's single-line no-progress diagnostic has
// a closed format. Don't try to parse arbitrary failed goal dumps.
fn failed(
    src: &str,
    report: &str,
    tag: &str,
    eligible: impl Iterator<Item = usize>,
) -> Option<BTreeSet<usize>> {
    let mut sites = BTreeMap::new();
    for i in eligible {
        let Some((prefix, _)) = src.split_once(&finish(i)) else {
            continue;
        };
        let line = prefix.lines().count() + 3; // third line of STANDARD
        sites.insert(line, i);
    }
    let mut retry = BTreeSet::new();
    let text = report.strip_suffix('\n')?.replace(",\n ", ", ");
    let mut lines = text.lines().peekable();
    let count = src.matches("#print axioms result").count();
    for i in 0..count {
        let mut failure = false;
        while let Some(line) = lines.next_if(|s| s.starts_with("<stdin>:")) {
            let n = line.strip_prefix("<stdin>:")?.strip_suffix(DIAGNOSTIC)?;
            if sites.get(&n.parse::<usize>().ok()?) != Some(&i) {
                return None;
            }
            failure = true;
        }
        let report = lines.next()?;
        if failure {
            // This is evidence only that Lean completed the failing
            // declaration. The entire report is discarded on replay.
            if report
                != format!(
                    "'Laser.Machine.result{i}_{tag}' depends on axioms: [propext, sorryAx, Quot.sound]"
                )
            {
                return None;
            }
            retry.insert(i);
        } else {
            super::axiom_line(report, i, tag).ok()?;
        }
    }
    if lines.next().is_some() || retry.is_empty() {
        return None;
    }
    Some(retry)
}

pub(super) fn retry(
    error: &str,
    file: &Path,
    src: &str,
    tag: &str,
    keys: impl Iterator<Item = usize>,
) -> Option<BTreeSet<usize>> {
    if !error.starts_with(
        "Lean did not prove the selected computation: Lean replay failed (exit status: 1):",
    ) {
        return None;
    }
    let report = file.with_extension("report");
    if report.metadata().ok()?.len() > 65536 {
        return None;
    }
    failed(src, &std::fs::read_to_string(report).ok()?, tag, keys)
}

fn finish(i: usize) -> String {
    let (_, tail) = super::PROOF.split_once("@FINISH@").unwrap();
    format!("{STANDARD}{tail}").replace("@INDEX@", &i.to_string())
}

// The same declaration can appear in the mixed provider projection.
// Keep the regular final tactics for fields that still need them.
pub(super) fn strengthen(src: &str, indices: &BTreeSet<usize>) -> String {
    let mut out = src.to_owned();
    for &i in indices {
        let original = finish(i);
        out = out.replacen(&original, &format!("{SOLVE}{original}"), 1);
    }
    out
}

#[test]
fn only_complete_failed_declarations_can_trigger_replay() {
    let src = format!("{}{}", finish(0), finish(1));
    let err = format!("<stdin>:3{DIAGNOSTIC}\n");
    let report = format!(
        "{err}'Laser.Machine.result0_ab' depends on axioms: [propext,\n sorryAx,\n Quot.sound]\n'Laser.Machine.result1_ab' depends on axioms: [propext]\n"
    );
    let check = |r: &str| failed(&src, r, "ab", [0].into_iter());
    let indices = check(&report).unwrap();
    let changed = strengthen(&src, &indices);
    assert_eq!(changed, format!("{SOLVE}{src}"));
    assert!(failed(&src, &report, "ab", std::iter::empty()).is_none());
    for other in [
        err,
        report.replace(":3:", ":2:"),
        report.replace("ab'", "ba'"),
        report.replace("made no progress", "timed out"),
        report.replace("[propext]", "[sorryAx]"),
        format!("{report}unknown\n"),
        report.trim_end().to_owned(),
    ] {
        assert!(check(&other).is_none());
    }
}
