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
    // @ref LLP 0043.025.008#revised-limits — both sums and the store now replay.
    assert!(
        good.contains("\"approved_sites\":[0,1,2,3,4,5,6]"),
        "{good}"
    );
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

const SCAN: &str = r#"pub fn scan(s: Slice[u8], pos: u32) -> u32:
  var i=pos
  let end=s.len
  while i<s.len and s[i]>=48: i+=1
  var n: u32=0
  for j in pos..<end:
    n+=i
  return n
"#;

const SEARCH: &str = r#"@export_abi
pub fn cp_reader_paint(store, properties: Slice[u32], count, kind, words, x: u32) -> u32:
  facets no_gc, fuel
  let props=properties.len/4
  for i in 0..<count:
    if kind!=0:
      for j in 0..<props:
        let p=4*j
      if words==0: continue
      if kind==3:
        if store.tail(x).len==0: return 1
        continue
  return 0
"#;

// @ref LLP 0043.022#test — later views fill the map before the first loop.
#[test]
fn the_post_call_cut_sees_the_fresh_binder_guard() {
    let t = Trial::new("binder");
    let mut source = String::from(
        r#"fn ce_state_append(edit dst: Slice[u32], edit n: u32, tag: u32) -> u32:
  if n>=dst.len: return 1
  dst[n]=tag
  n+=1
  return 0

@export_abi
pub fn test_ce_state_append() -> bool:
  var a: FixedArray[u32, 7]=fixed_new()
  var n: u32=0
  for i in 0..<7:
    if ce_state_append(edit dst: a.as_mut_slice(), edit n:, tag: i)!=0 or a[i]!=i: return false
"#,
    );
    source.push_str(&"  if ce_state_append(edit dst: a.as_mut_slice(), edit n:, tag: 0)!=1 or ce_state_append(edit dst: a.as_mut_slice(), edit n:, tag: 0)!=1: return false\n".repeat(15));
    source.push_str("  return n==7\n");
    let w = witness(&source);
    assert!(w.contains("(for 33 u32"));
    let result = replay(&t, &w);
    assert!(!result.contains("\"cutpoints_ok\":false"), "{result}");
    assert!(result.contains("\"approved_sites\":[2,4,5,"), "{result}");
    for changed in [
        w.replacen("(le ((33 1)) 6) ", "", 1),
        w.replacen("(lit 7 u32) 0 ((flen", "(opaque u32) 0 ((flen", 1),
    ] {
        assert_ne!(w, changed);
        assert!(replay(&t, &changed).contains("\"cutpoints_ok\":false"));
    }
    assert!(verify(&t, &source, true).contains("\"lean_approved_sites\":33"));
    t.run(LASER, &["test", "frame.lsrk"], true);
}

// @ref LLP 0043.023#selective-retry — corrupt a shared jump proof.
// @ref LLP 0043.024#retry-evidence — a written bound invalidates the loop.
#[test]
fn loop_endpoints_need_proofs_from_every_jump() {
    let t = Trial::new("jump");
    for (source, edge, endpoint, body, second) in [
        (SCAN, "1 1", 3, "4 ((assign 5", "(brk) () 3"),
        (SEARCH, "0 2", 5, "3 ((assign 10", " cont) () 6"),
    ] {
        let w = witness(source);
        let good = replay(&t, &w);
        assert!(good.contains("\"cutpoints_ok\":true"), "{good}");
        assert_eq!(w, witness(source));
        let proof = format!("({edge} ((fcg ((0 1)");
        let wrong = format!("({edge} ((fcg ((9999 1)");
        let (cut, first) = body.split_once(" (").unwrap();
        let write = format!("{cut} ((assign {endpoint} u32 (lit 0 u32)) {first}");
        // Change only the second jump's context. The first jump and
        // its proof still agree, but the same indices no longer suffice.
        let (lead, jump) = second.split_at(1);
        let same = format!("{lead}(assign {endpoint} u32 (var {endpoint} u32)) {jump}");
        let control = w.replacen(second, &same, 1);
        assert_ne!(w, control);
        assert_eq!(good, replay(&t, &control));
        let moved = format!("{lead}(assign {endpoint} u32 (lit 2 u32)) {jump}");
        for changed in [
            w.replacen(&proof, &wrong, 1),
            w.replacen(body, &write, 1),
            w.replacen(second, &moved, 1),
        ] {
            assert_ne!(w, changed, "{edge}");
            let log = replay(&t, &changed);
            assert!(
                log.contains("\"cutpoints_ok\":false") && log.contains("\"approved_sites\":[]"),
                "{log}"
            );
        }
        let report = verify(&t, source, true);
        assert!(!report.contains("LEAN_CUTPOINT_FAIL"), "{report}");
    }
}

#[test]
fn direct_slice_and_arena_lengths_after_a_scan() {
    let t = Trial::new("lengths");
    let slice = SCAN
        .replace("  let end=s.len\n", "")
        .replace("pos..<end", "pos..<s.len");
    let arena = slice
        .replace("Slice[u8]", "Arena[u32]")
        .replace("s[i]", "s.get(i)");
    for source in [slice, arena] {
        let report = verify(&t, &source, true);
        assert!(!report.contains("LEAN_CUTPOINT_FAIL"), "{report}");
    }
}

// @ref LLP 0043.025.009#decision-test — no source invariant is needed.
const PACK: &str = r#"pub fn pack(xs:Slice[u32],ys:Slice[u32],edit dst:Slice[u32])->u32:
  facets no_gc, fuel
  if xs.len>0xfffffffd or ys.len>0xfffffffd-xs.len: return 0xffffffff
  if dst.len<xs.len+ys.len: return 0xffffffff
  var n:u32=0
  for i in 0..<xs.len:
    if xs[i]==0: continue
    dst[n]=xs[i]
    n+=1
  for i in 0..<ys.len:
    if ys[i]==0: continue
    dst[n]=ys[i]
    n+=1
  return n
"#;

#[test]
fn two_filters_use_the_same_capacity() {
    let t = Trial::new("two_filters");
    let full = |s: &str, last: usize| {
        let w = witness(s);
        let result = replay(&t, &w);
        let ids = (0..=last)
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert!(
            result.contains(&format!("\"approved_sites\":[{ids}]")),
            "{result}"
        );
    };
    full(PACK, 9);
    full(
        &PACK.replace(
            "xs.len>0xfffffffd or ys.len>0xfffffffd-xs.len",
            "ys.len>0xfffffffd or xs.len>0xfffffffd-ys.len",
        ),
        9,
    );
    full(
        &PACK.replace(" or ys.len>", ": return 0xffffffff\n  if ys.len>"),
        9,
    );
    for extra in ["if xs[i]==1: continue", "if xs[i]==42: continue"] {
        full(
            &PACK.replace(
                "    dst[n]=xs[i]",
                &format!("    {extra}\n    dst[n]=xs[i]"),
            ),
            10,
        );
    }
    full(
        &PACK.replace(
            "if xs[i]==0: continue",
            "if xs[i]==0: break\n    if xs[i]==1: break",
        ),
        10,
    );
    full(
        &PACK.replace(
            "if xs[i]==0: continue\n    dst[n]=xs[i]\n    n+=1",
            "if xs[i]!=0:\n      dst[n]=xs[i]\n      n+=1",
        ),
        9,
    );
    let stats = PACK
        .replace("var n:u32=0", "var stats:u32=0\n  var n:u32=0")
        .replace("dst[n]=xs[i]", "stats+=1\n    dst[n]=xs[i]");
    let result = replay(&t, &witness(&stats));
    assert!(
        result.contains("\"approved_sites\":[0,1,2,4,5,6,7,8,9,10]"),
        "{result}"
    );
    let mixed = PACK.replacen("    n+=1", "    n+=1\n    if xs[i]==1: continue", 1);
    let result = replay(&t, &witness(&mixed));
    assert!(
        result.contains("\"approved_sites\":[0,1,2,3,4,5,6,7,8"),
        "{result}"
    );
    let w = witness(PACK);
    for changed in [
        w.replacen("(assign 3 u32 (lit 0", "(assign 3 u32 (lit 1", 1),
        w.replacen("(cont)", "((assign 3 u32 (lit 42 u32)) cont)", 1),
        w.replacen(
            "(bin 5 add (var 3 u32) (lit 1",
            "(bin 5 add (var 3 u32) (lit 2",
            1,
        ),
    ] {
        assert_ne!(w, changed);
        let bad = replay(&t, &changed);
        assert!(
            bad.contains("\"cutpoints_ok\":false") && bad.contains("\"approved_sites\":[]"),
            "{bad}"
        );
    }
}

#[test]
fn only_the_successful_store_can_assume_the_index_fits() {
    let t = Trial::new("pack_edges");
    let check = |s: &str, site: u32| {
        let result = replay(&t, &witness(s));
        assert!(result.contains("\"cutpoints_ok\":true"), "{s}\n{result}");
        let (_, tail) = result.split_once("\"approved_sites\":[").unwrap();
        let (ids, _) = tail.split_once(']').unwrap();
        assert!(
            !ids.split(',').any(|v| v == site.to_string()),
            "{s}\n{result}"
        );
    };
    let edited = format!(
        "fn bump(edit n:u32) -> u32:\n  n+=1\n  return n\n{}",
        PACK.replace("dst[n]=xs[i]", "let skip=bump(edit n:)\n    dst[n]=xs[i]")
    );
    let result = replay(&t, &witness(&edited));
    assert!(
        result.contains("\"approved_sites\":[1,2,3,4,5,7,8,9,11]"),
        "{result}"
    );
    check(&PACK.replace("n:u32=0", "n:u32=1"), 4);
    check(
        &PACK.replacen("    n+=1", "    n+=1\n    dst[n]=xs[i]\n    n+=1", 1),
        7,
    );
    check(
        &PACK.replacen(
            "    n+=1",
            "    n+=1\n    if xs[i]==1:\n      n+=1\n      continue",
            1,
        ),
        10,
    );
    check(
        &PACK.replace(
            "if xs[i]==0: continue",
            "if xs[i]==0:\n      n=dst.len\n      break",
        ),
        8,
    );
    check(
        &PACK.replace(
            "if dst.len<xs.len+ys.len:",
            "if dst.len<xs.len+ys.len and xs.len==0:",
        ),
        4,
    );
    check(
        &PACK.replace(
            "xs.len>0xfffffffd or ys.len>0xfffffffd-xs.len",
            "ys.len>0xfffffffd-xs.len or xs.len>0xfffffffd",
        ),
        0,
    );
    check(
        &PACK.replace(
            "  if xs.len>0xfffffffd or ys.len>0xfffffffd-xs.len: return 0xffffffff\n",
            "",
        ),
        0,
    );
}
