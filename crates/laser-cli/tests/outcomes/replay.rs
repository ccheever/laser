//! Recheck the proposed witnesses with the same Lean binary used for builds.
use super::{LASER, Trial};

const PREFIX: &str = r#"pub fn copy_message(name: Slice[u8], edit dst: Slice[u8]) -> u32:
  let prefix=b"published scene: "
  if dst.len<prefix.len or dst.len-prefix.len<name.len: return 0
  for j in 0..<prefix.len: dst[j]=prefix[j]
  for k in 0..<name.len: dst[prefix.len+k]=name[k]
  return prefix.len+name.len
"#;

const SUM: &str = r#"pub fn add(first,at:u32) -> u64:
  facets no_gc
  certify no_alloc, no_trap
  return as_u64(first)+as_u64(at)
"#;

const AXIS: &str = r#"pub fn read(grid:Slice[u32]) -> u32:
  facets no_gc, fuel
  certify no_alloc, no_trap
  requires grid.len==4
  var outv:u32=0
  for i in 0..<4:
    let axis=i%2
    outv=grid[2+axis]
  return outv
"#;

fn witness(source: &str) -> String {
    let beam = laser_syntax::compact::lower(source).unwrap();
    let m = laser_ir::elaborate_k("frame", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::build_module_lsrw(&m, "frame", "test").0
}

fn replay(t: &Trial, text: &str) -> String {
    let check = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    t.write("frame.lsrw", text);
    t.run(check.to_str().unwrap(), &["frame.lsrw"], true)
}

fn verify(t: &Trial, source: &str, ok: bool) -> String {
    t.write("frame.lsrk", source);
    t.run(LASER, &["verify", "frame.lsrk", "--lean", "--json"], ok)
}

// @ref LLP 0043.015.001#controls — corrupt each edge independently.
#[test]
fn second_counted_loop_gets_only_proved_ranges() {
    let t = Trial::new("ranges");
    let w = witness(PREFIX);
    let good = replay(&t, &w);
    assert!(good.contains("\"approved_sites\":[0,1,2,4]"), "{good}");
    for edge in ["1 0", "1 1", "2 0"] {
        let start = format!("({edge} ((fcg ((");
        let (left, rest) = w.split_once(&start).unwrap();
        let (_, tail) = rest.split_once(' ').unwrap();
        let log = replay(&t, &format!("{left}{start}9999 {tail}"));
        assert!(
            log.contains("\"cutpoints_ok\":false") && log.contains("\"approved_sites\":[]"),
            "{log}"
        );
    }
    let nested=PREFIX.replace("for j in 0..<prefix.len: dst[j]=prefix[j]",
        "for j in 0..<name.len:\n    if j==2: break\n    if j==0: continue\n    for z in 0..<1: dst[z]=prefix[z]");
    assert!(!verify(&t, &nested, true).contains("LEAN_CUTPOINT_FAIL"));
}

// @ref LLP 0043.015.002#controls — no bounds by syntactic type alone.
#[test]
fn widening_is_checked_against_the_current_hypotheses() {
    let t = Trial::new("widen");
    let w = witness(SUM);
    assert!(replay(&t, &w).contains("\"approved_sites\":[0]"));
    for changed in [
        w.replace("(var 1 u32)", "(var 1 i32)"),
        w.replace("(1 u32)) () u64", "(1 u64)) () u64"),
        w.replace("(var 1 u32)", "(var 8 u32)"),
        w.replace("(var 1 u32) u64", "(var 1 u32) u8"),
        w.replace("(fcg ((3 2))", "(fcg ((0 2))"),
    ] {
        assert_ne!(w, changed);
        assert!(
            replay(&t, &changed).contains("\"approved_sites\":[]"),
            "{changed}"
        );
    }
    verify(&t, &SUM.replace("as_u64(at)", "as_u64(first)"), true);
    verify(
        &t,
        &SUM.replace("first,at:u32", "first,at:u64")
            .replace("as_u64(first)+as_u64(at)", "first+1"),
        false,
    );
}

// @ref LLP 0043.015.003#controls — the bound belongs to one assignment.
#[test]
fn unsigned_remainder_cannot_outlive_an_overwrite() {
    let t = Trial::new("remainder");
    let w = witness(AXIS);
    assert!(replay(&t, &w).contains("\"approved_sites\":[0,1,2]"));
    let modified = w.replace("rem (var 1 u32) (lit 2 u32)", "rem (var 1 u32) (lit 3 u32)");
    assert_ne!(modified, w);
    assert!(!replay(&t, &modified).contains("\"approved_sites\":[0,1,2]"));
    verify(&t, &AXIS.replace("==4", "==6"), true);
    let short = AXIS.replace("==4", "==3");
    for bad in [
        short.clone(),
        short.replace("2+axis", "2+i%2"),
        AXIS.replace("let axis=i%2", "var axis=i%2\n    if i==1: axis=2"),
        AXIS.replace("i%2", "i%0"),
        AXIS.replace("i%2", "i%grid[0]"),
        AXIS.replace("i%2", "i%4294967295"),
    ] {
        let r = verify(&t, &bad, false);
        assert!(r.contains("failed certify no_trap"), "{r}");
    }
    let run = short.replace("  certify no_alloc, no_trap\n", "")
        + "pub fn test_short() -> bool:\n  var a:FixedArray[u32,3]=fixed_new()\n  return read(grid:a.as_slice())==0\n";
    t.write("frame.lsrk", &run);
    let log = t.run(LASER, &["test", "frame.lsrk"], false);
    assert!(log.to_lowercase().contains("bounds"), "{log}");
}
