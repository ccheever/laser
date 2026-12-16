use std::{fs, process::Command};

// @ref LLP 0035.003#acceptance — the sum fits in a machine word even
// in the one-past mutation. Only the strict bound permits the read.
#[test]
fn lean_closes_cursor_sums_but_keeps_the_endpoint_check() {
    let dir = std::env::temp_dir().join(format!("laser-cursor-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let verify = |program: &str, expected| {
        fs::write(dir.join("window.lsrk"), program).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env("LASER_LEAN_CHECK", &checker)
            .args(["verify", "window.lsrk", "--lean", "--json"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(expected), "{program} {result:?}");
        String::from_utf8(result.stdout).unwrap()
    };
    let line = include_str!("../../../examples/line_hash.lsrk");
    let lookup = "@export_abi
pub fn page_entry(slots: Slice[u32], page, index: u32) -> u32:
  facets no_gc
  certify no_alloc, no_trap
  if page>=slots.len: return 0
  let entries=slots.len-page
  if index<entries: return slots[page+index]
  return 0
";
    for program in [line, lookup] {
        let msg = verify(program, 0);
        assert!(msg.contains(r#""lean_certify_ok":true"#), "{msg}");
    }
    let past = verify(&lookup.replace("index<entries", "index<=entries"), 1);
    // Tier 1 may still suggest an arithmetic repair. Inspect the Lean sites.
    assert!(past.contains(r#""site_kind":"bounds_check""#), "{past}");
    assert!(!past.contains(r#""site_kind":"arith_overflow""#), "{past}");
    for bad in [
        line.replace("budget<available", "budget>available"),
        line.replace("let available=end-at", "let available=end"),
    ] {
        let msg = verify(&bad, 1);
        assert!(msg.contains(r#""site_kind":"arith_overflow""#), "{msg}");
    }
    fs::remove_dir_all(dir).unwrap();
}
