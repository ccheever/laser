use crate::{project, token_bound, LexFn, Padded, Refusal, Token};
use std::path::Path;

/// [inferred] Compare every public/withheld fixture, collecting all failures.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — goldens exercise the shared projection
pub fn check_goldens(lex: LexFn, fixtures_dir: impl AsRef<Path>) -> Result<usize, String> {
    let mut failures = Vec::new();
    let mut checked = 0;
    for split in ["public", "withheld"] {
        let dir = fixtures_dir.as_ref().join(split);
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                failures.push(format!("{}: {e}", dir.display()));
                continue;
            }
        };
        let mut paths = Vec::new();
        for entry in entries {
            match entry {
                Ok(e) if e.path().extension().is_some_and(|e| e == "exact") => paths.push(e.path()),
                Ok(_) => {}
                Err(e) => failures.push(format!("{}: {e}", dir.display())),
            }
        }
        paths.sort();
        if paths.is_empty() {
            failures.push(format!("{}: no .exact fixtures", dir.display()));
        }
        for path in paths {
            let compare = || -> Result<(), String> {
                let src = std::fs::read(&path).map_err(|e| e.to_string())?;
                std::str::from_utf8(&src).map_err(|e| e.to_string())?;
                let golden =
                    std::fs::read(path.with_extension("jsonl")).map_err(|e| e.to_string())?;
                let padded = Padded::new(&src);
                let mut toks = vec![Token::default(); token_bound(src.len())];
                let mut refs = [Refusal::default(); 20];
                let out = unsafe {
                    lex(
                        padded.as_ptr(),
                        src.len(),
                        toks.as_mut_ptr(),
                        toks.len(),
                        refs.as_mut_ptr(),
                    )
                };
                if out.ntok > toks.len() || out.nref > refs.len() || out.consumed > src.len() {
                    return Err(format!("invalid LexOut: {out:?}"));
                }
                let actual = project(&src, out, &toks, &refs);
                if actual.as_bytes() != golden {
                    let at = actual
                        .bytes()
                        .zip(&golden)
                        .position(|(a, b)| a != *b)
                        .unwrap_or(actual.len().min(golden.len()));
                    return Err(format!(
                        "byte {at}: projection {} bytes, golden {} bytes",
                        actual.len(),
                        golden.len()
                    ));
                }
                Ok(())
            };
            checked += 1;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(compare)) {
                Ok(Ok(())) => {}
                Ok(Err(e)) => failures.push(format!("{}: {e}", path.display())),
                Err(_) => failures.push(format!("{}: lexer/projection panicked", path.display())),
            }
        }
    }
    if failures.is_empty() {
        Ok(checked)
    } else {
        Err(format!(
            "{} failures across {checked} fixtures:\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}
