//! Differential cases linked only against the unmodified reference crate.
use super::k;
#[path = "adapter/display_rows.rs"]
mod display_rows;
#[path = "../../bake/oracle/adapter/plan.rs"]
mod pack;

pub fn display(mut e: contract::CompileError, raw: &[u8], seed: u32) {
    use std::os::unix::ffi::OsStrExt;
    e.file = Some(std::path::Path::new(std::ffi::OsStr::from_bytes(raw)).into());
    e.span = contract_syntax::Span::at(seed, seed.rotate_left(7), 0, 0);
    if seed & 1 == 1 {
        e.pass = "syntax";
    }
    let mut batch = display_rows::Rows::new();
    let warning = k::cli_compile_error_is_warning(e.pass.as_bytes()).unwrap();
    assert_eq!(warning, e.is_warning(), "{e:?}");
    batch.push(
        warning as u32,
        &e.span,
        e.file.as_deref(),
        &e.id,
        &e.message,
    );
    let expected = contract::format_compile_errors(&[e]);
    let mut dst = vec![0u8; expected.len()];
    let n = k::cli_format_compile_errors(&batch.text, &batch.rows, &mut dst).unwrap();
    assert_eq!(n, expected.len() as i64, "{raw:?}");
    assert_eq!(dst, expected.as_bytes(), "{raw:?}");
}

pub fn import(seed: u32) {
    let names = format!("Card{seed}");
    let path = format!("./ui{seed}.contract");
    let src = format!("use {names} from \"{path}\"\ncomponent App\n  view\n    {names}()\n");
    let e = contract::compile(&src).unwrap_err();
    assert_eq!(e.id, "contract-use-unresolved", "{src:?}");
    let mut dst = [0; 512];
    let n = k::cli_driver_unresolved(
        names.as_bytes(),
        &[names.len() as u32],
        path.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert_eq!(n, e.message.len() as i64, "{src:?}");
    assert_eq!(&dst[..n as usize], e.message.as_bytes(), "{src:?}");
}

pub fn prototype() -> exact_plan::Plan {
    contract::compile(
        "component App:\n  resource sample = fixture() as shape number\n  view:\n    text \"x\"\n",
    )
    .unwrap()
}
pub fn shape(prototype: &exact_plan::Plan, seed: u32) {
    let sources = [
        "exactMIDI",
        "exactActivities",
        "exactDelivery",
        "exactViewport",
        "exactPage",
        "exactTransport",
    ];
    let mut builder = exact_plan::builder::PlanBuilder::from_plan(prototype.clone());
    let source = builder.str(sources[seed as usize % sources.len()]);
    let name = builder.str(&format!("sample{seed}"));
    let mut plan = builder.finish().unwrap();
    plan.resources[0].source = source;
    plan.resources[0].name = name;
    let mut dst = [0; 4096];
    let n = k::cli_driver_shapes(&pack::pack(&plan), &mut dst).unwrap();
    let Err(contract::BakeError::Lint { id, message, .. }) = contract::check(&plan) else {
        panic!("seed {seed}");
    };
    let expected = format!("{id}\0{message}");
    assert_eq!(n, expected.len() as i64, "seed {seed}");
    assert_eq!(&dst[..n as usize], expected.as_bytes(), "seed {seed}");
}

// Compare the first refusal or the warning rows with the public snapshot
// entry, including the case where the only analysis errors are stale reads.
pub fn snapshot(i: usize, seed: u32) {
    let src = if i % 16 == 0 {
        format!(
            "component App\n  state a = {}\n  state b = 2\n  action swap\n    a = b\n    b = a\n  view\n    text \"${{a}} ${{b}}\"\n",
            seed % 1000
        )
    } else {
        format!("component App\n  state x{seed} = (\n")
    };
    let (result, warnings) = contract::testing::compile_snapshot(&src);
    let mut out = [99; 9];
    match contract_syntax::parse(&src) {
        Err(e) => {
            let e = contract::CompileError::from(e);
            let n = k::cli_snapshot_batch(21, 0, e.id.as_bytes(), &[e.id.len() as u32], &mut out)
                .unwrap();
            assert_eq!((n, out[0]), (0, 0), "{src:?}");
            assert_eq!(result.unwrap_err().id, e.id, "{src:?}");
            assert!(warnings.is_empty(), "{src:?}");
        }
        Ok(file) => {
            let checked =
                contract_types::check_all(&file, false, contract_lower::tags::style, None).unwrap();
            let stale = contract_analyze::read_after_assign(&checked);
            let errors = contract_analyze::check_all(&checked)
                .err()
                .unwrap_or_default();
            for (op, rows) in [(30, stale), (31, errors)] {
                let mut ids = Vec::new();
                let mut ends = Vec::new();
                for e in &rows {
                    ids.extend_from_slice(e.id.as_bytes());
                    ends.push(ids.len() as u32);
                }
                let n = k::cli_snapshot_batch(
                    op,
                    if op == 30 { rows.len() as u32 } else { 0 },
                    &ids,
                    &ends,
                    &mut out,
                )
                .unwrap();
                if op == 30 {
                    assert_eq!(n, warnings.len() as i64, "{src:?}");
                    for (j, w) in warnings.iter().enumerate() {
                        assert_eq!(
                            (rows[out[2 * j] as usize].id, out[2 * j + 1], w.pass),
                            (w.id.as_str(), 2, "warning"),
                            "{src:?}"
                        );
                    }
                } else {
                    assert_eq!(n, 0, "{src:?}");
                    assert_eq!(
                        rows.get(out[0] as usize).map(|e| e.id),
                        result.as_ref().err().map(|e| e.id.as_str()),
                        "{src:?}"
                    );
                }
            }
        }
    }
}

mod journal {
    include!(concat!(env!("TMPDIR"), "/journal.rs"));
}
pub fn trap(i: usize, seed: u32) {
    let number = match i % 7 {
        0 => format!("+{seed}"),
        1 => format!("-{seed}"),
        2 => format!("{seed}99999999"),
        3 => format!("0000{seed}"),
        4 => format!("{seed}(site 2"),
        5 => format!("{}\n{seed}", char::from(i as u8)),
        _ => seed.to_string(),
    };
    let marker = if i % 13 == 0 {
        " trapped"
    } else {
        " trapped Trap("
    };
    let end = if i % 3 == 0 { "" } else { ")" };
    let line = format!("{marker} code (site {number}{end}");
    let expected = match journal::check(&line) {
        Ok(()) => 0,
        Err(contract::BakeError::Lint { site, .. }) => site.map_or(1, |v| i64::from(v.0) + 2),
        other => panic!("{line:?} {other:?}"),
    };
    assert_eq!(
        k::cli_driver_trap(line.as_bytes()).unwrap(),
        expected,
        "{line:?}"
    );
}
