//! @ref LLP 0041#native-port-repairs — exercise the ports through the public driver.
use super::{LASER, Trial};
use std::fs;

#[test]
fn arena_push_respects_the_last_complete_slot() {
    let t = Trial::new("arena");
    t.write(
        "arena.lsrk",
        r#"record Row:
  flag: u8
  key: u64

pub fn test_plan_push() -> bool:
  var cells: Arena[u64]=arena_new(1)
  return not cells.push(0) and cells.len==0

pub fn test_final_slot() -> bool:
  var cells: Arena[u64]=arena_new(1039)
  if not cells.fill(128,9): return false
  if not cells.push(88): return false
  if cells.push(42): return false
  if cells.len!=129 or cells[128]!=88 or cells[0]!=9: return false
  if not cells.pop(): return false
  if not cells.push(7): return false
  return cells.len==129 and cells[128]==7

pub fn test_small_budgets() -> bool:
  var bytes: Arena[u8]=arena_new(1)
  if not bytes.push(255) or bytes.push(0): return false
  var words: Arena[u32]=arena_new(7)
  if not words.push(1) or words.push(2): return false
  words.clear()
  if not words.push(3) or words.push(4): return false
  return bytes[0]==255 and words[0]==3

pub fn test_padded_record() -> bool:
  var rows: Arena[Row]=arena_new(31)
  let r=Row(flag:1,key:7)
  if not rows.push(r) or rows.push(r): return false
  return rows.len==1 and rows[0].key==7

pub fn test_unlimited() -> bool:
  var cells: Arena[u64]=arena_new(0)
  if not cells.fill(129,1) or not cells.push(2): return false
  return cells.len==130 and cells[128]==1 and cells[129]==2
"#,
    );
    let log = t.run(LASER, &["test", "arena.lsrk", "--json"], true);
    assert!(log.contains("\"passed\":5"), "{log}");
}

const SLICES: &str = r#"@export_abi
pub fn copy_key(keys: Slice[i64], edit dst: Slice[i64], flags: Slice[bool], edit seen: Slice[bool]) -> i64:
  facets no_gc
  dst[1]=keys[1]
  seen[1]=flags[1]
  return keys[1]

@export_abi
pub fn test_base_signed() -> bool:
  var keys: FixedArray[i64,2]=fixed_new()
  var dst: FixedArray[i64,2]=fixed_new()
  var flags: FixedArray[bool,2]=fixed_new()
  var seen: FixedArray[bool,2]=fixed_new()
  keys[1]=-4294967297
  flags[1]=true
  let v=copy_key(keys:keys.as_slice(),edit dst:dst.as_mut_slice(),flags:flags.as_slice(),edit seen:seen.as_mut_slice())
  return v==keys[1] and dst[1]==v and dst[0]==0 and seen[1] and not seen[0]
"#;

#[test]
fn signed_and_boolean_slices_preserve_element_type_across_the_abi() {
    let t = Trial::new("signed");
    t.write("decision.lsrk", SLICES);
    let log = t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    assert!(log.contains("\"passed\":1"), "{log}");
    t.build(SLICES, true);
    let lib = || fs::read(t.0.join("libdecision.a")).unwrap();
    let first = lib();
    t.build(SLICES, true);
    assert!(first == lib(), "rebuilding changed the native archive");
    t.write(
        "caller.rs",
        r#"mod decision;
fn main() {
    let mut dst = [1, 2, 3];
    let mut seen = [true, false, false];
    let v = decision::copy_key(&[9, i64::MIN], &mut dst, &[false, true], &mut seen);
    assert_eq!(v, Ok(i64::MIN));
    assert_eq!(dst, [1, i64::MIN, 3]);
    assert_eq!(seen, [true, true, false]);
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "caller.rs",
            "-Lnative=.",
            "-lstatic=decision",
        ],
        true,
    );
    t.run("./caller", &[], true);
}

#[test]
fn counted_field_is_stable_but_sum_overflow_still_needs_a_check() {
    let t = Trial::new("counted");
    const SRC: &str = "record PlanTest:
  width: u32
fn plan_loop(t: PlanTest) -> u32:
  var x: u32=0
  for j in 0..<t.width:
    x+=j
  return x
";
    let verify = |source: &str, success| {
        t.write("plan.lsrk", source);
        t.run(LASER, &["verify", "plan.lsrk", "--lean", "--json"], success)
    };
    let r = verify(SRC, true);
    assert!(
        r.contains("\"lean_certify_ok\":true") && r.contains("LEAN_CERT_MISSING"),
        "{r}"
    );
    let r = verify(&SRC.replace("  var x", "  certify no_trap\n  var x"), false);
    assert!(
        r.contains("arith_overflow") && !r.contains("LEAN_CUTPOINT_FAIL"),
        "{r}"
    );
    let extra = (0..36)
        .map(|i| format!("  let x{i}: u32={i}\n"))
        .collect::<String>();
    let r = verify(&SRC.replace("  var x", &(extra + "  var x")), false);
    assert!(
        r.contains("LEAN_CUTPOINT_FAIL") && r.contains("\"lean_approved_sites\":0"),
        "{r}"
    );
    t.write(
        "edit.lsrk",
        "record PlanTest:
  width: u32
fn count(edit t: PlanTest) -> u32:
  facets no_gc, fuel
  var n: u32=0
  for j in 0..<t.width:
    t.width=0
    n+=1
  return n
pub fn test_loop() -> bool:
  facets no_gc, fuel
  var t=PlanTest(width:3)
  let visited=count(edit t:)
  return visited==3 and t.width==0
",
    );
    let r = t.run(LASER, &["test", "edit.lsrk", "--json"], true);
    assert!(r.contains("\"passed\":1"), "{r}");
}
