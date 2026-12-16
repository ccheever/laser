use crate::{AdmitCounts, BuildError};
use exact_js_admit::GrantedCapabilities;
use ts_k_ffi::{admission::ffi::ts_admission, sourcemap::ffi::ts_map};

fn word(report: &[u8], offset: usize) -> usize {
    u32::from_le_bytes(report[offset..offset + 4].try_into().unwrap()) as usize
}

pub fn admit_bundle_with_origins(
    bundle: &str,
    map: &str,
    inputs: &[&str],
    grants: GrantedCapabilities,
) -> Result<(String, bool, AdmitCounts), BuildError> {
    let mut paths = Vec::new();
    let ends = inputs
        .iter()
        .map(|name| {
            paths.extend_from_slice(name.as_bytes());
            u32::try_from(paths.len()).unwrap()
        })
        .collect::<Vec<_>>();
    let mut rows = vec![0; bundle.split_inclusive('\n').count() * 5];
    let n = map.len();
    let valid = ts_map(
        map.as_bytes(),
        bundle.as_bytes(),
        &paths,
        &ends,
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut rows,
    )
    .unwrap();
    if !valid {
        return Err(crate::bundle_error(
            "invalid source map for the immediate bundler inputs",
        ));
    }
    let bits = grants.clock as u32 + 2 * grants.timers as u32 + 4 * grants.crypto_random as u32;
    let mut job = [0; 7];
    let mut state = [0; 24];
    let mut tokens = vec![0; 18 * bundle.len().min(4096) + 36];
    let mut cooked = vec![0; bundle.len()];
    let mut report = vec![0; 1024 + bundle.len().min(4096) * 2];
    let mut dst = vec![0; bundle.len()];
    loop {
        let status = ts_admission(
            bundle.as_bytes(),
            &rows,
            bits,
            &mut job,
            &mut state,
            &mut tokens,
            &mut cooked,
            &mut report,
            &mut dst,
        )
        .unwrap();
        match status {
            0 => break,
            3 => {
                tokens.resize(tokens.len() * 2, 0);
                cooked.resize(dst.len(), 0);
            }
            4 => report.resize(report.len() * 2, 0),
            5 => dst.resize(dst.len() * 2, 0),
            6 | 7 => {
                let p = job[4] as usize;
                let mid = p + 28 + word(&report, p + 20);
                let symbol = std::str::from_utf8(&report[p + 28..mid]).unwrap();
                if status == 7 {
                    return Err(BuildError::new(
                        "contract-ts-admission",
                        format!("bundle refused: forbidden global `{symbol}`"),
                    ));
                }
                let reason =
                    std::str::from_utf8(&report[mid..mid + word(&report, p + 24)]).unwrap();
                let l = job[6] as usize;
                let location = rows
                    .chunks_exact(5)
                    .nth(l - 1)
                    .filter(|r| r[2] != 0)
                    .map(|r| crate::Location {
                        file: inputs[r[2] as usize - 1].into(),
                        line: r[3],
                        col: r[4],
                    });
                let where_str = match &location {
                    Some(loc) => format!(
                        "{}:{}:{} (bundle line {l})",
                        loc.file.display(),
                        loc.line,
                        loc.col
                    ),
                    None => format!("bundle line {l}"),
                };
                let tag = ["app", "node_modules"][job[5] as usize];
                let hint = if symbol == "[<dynamic>]" {
                    "; use `switch`/`if` or `Map.get(...)` instead of dynamic object key indexing (`obj[key]`), or `.at(i)` for array lookup"
                } else {
                    ""
                };
                return Err(BuildError {
                    code: "contract-ts-admission",
                    message: format!(
                        "JS admission refused `{symbol}` in {tag} at {where_str}: {reason}{hint}"
                    ),
                    location,
                });
            }
            _ => panic!("invalid admission job {status}"),
        }
    }
    dst.truncate(job[3] as usize);
    let out = String::from_utf8(dst).unwrap();
    let intl = detect_uses_intl(&out);
    let counts = AdmitCounts {
        sourcemap_lines: job[0] as usize,
        admit_bytes: job[1] as usize,
        admit_segments: job[2] as usize,
        prelude_bytes: out.len(),
        intl_bytes: out.len(),
    };
    Ok((out, intl, counts))
}
fn is_intl_member_method(name: &str) -> bool {
    ts_k_ffi::policy::ffi::ts_intl(name.as_bytes()).unwrap()
}
