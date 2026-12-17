//! @ref LLP 0049.005#revision — check the entire proposed image
//! from independent numeric expectations, including both guards.
use super::*;
use std::collections::BTreeSet;
const PAIR: &str = include_str!("../../../../../examples/crossing/paired.lsrk");
const THREE: &str = include_str!("../../../../../examples/crossing/local/offsets.lsrk");

fn matches(ws: &[u32], a: u32, b: u32) -> bool {
    if ws.len() != 21 {
        return false;
    }
    let n = ws[2] & 31;
    let m = ws[3] & 31;
    let left = (ws[6] >> 5) & 31;
    let right = (ws[7] >> 5) & 31;
    let l = ws[6] & 31;
    let r = ws[7] & 31;
    let tmp = ws[10] & 31;
    let out = ws[17] & 31;
    let regs = [n, m, left, right, l, r, tmp, out, a, b];
    if regs.iter().any(|&x| x > 15) || regs.into_iter().collect::<BTreeSet<_>>().len() != regs.len()
    {
        return false;
    }
    ws == [
        0xd2800060 | a,
        0xd28000e0 | b,
        0x53007c00 | n << 5 | n,
        0x53007c00 | m << 5 | m,
        0xb40001a0 | n,
        0xb4000180 | m,
        0xf9400000 | left << 5 | l,
        0xf9400000 | right << 5 | r,
        0xb4000160 | r,
        0xca000000 | l << 16 | a << 5 | a,
        0x8b000000 | r << 16 | b << 5 | tmp,
        0x8b000000 | a << 16 | tmp << 5 | b,
        0xf8008400 | left << 5 | b,
        0xf8008400 | right << 5 | a,
        0xf1000400 | m << 5 | m,
        0xf1000400 | n << 5 | n,
        0x54fffea1,
        0xd2800020 | out,
        0xd65f03c0,
        0xd2800000 | out,
        0xd65f03c0,
    ]
}

#[test]
fn guards_edits_and_live_values() {
    let module = checked(PAIR);
    let mut seen = BTreeSet::new();
    for a in 0..16 {
        for b in 0..16 {
            let req = format!("pair_edit,a=x{a},b=x{b}");
            let trial = Region::place_locals(&module, &req);
            if a == b {
                assert!(trial.err().unwrap().contains("both request"));
                continue;
            }
            let (mut g, _) = trial.unwrap();
            let ws = g.code.iter().map(|x| x.word).collect::<Vec<_>>();
            assert!(matches(&ws, a, b));
            assert!(seen.insert(ws));
            for line in ["[1] [] => 1 [1] []", "[] [9] => 1 [] [9]"] {
                assert!(g.compare(line, 1000, 1000).unwrap());
            }
            let visits = |g: &Region<'_>| {
                g.report
                    .instructions
                    .iter()
                    .filter(|s| s.memory.is_some())
                    .map(|s| s.visits)
                    .sum::<u64>()
            };
            assert_eq!(visits(&g), 0);
            assert!(g.compare("[1,2] [3] => 1 [12,2] [2]", 1000, 1000).unwrap());
            assert_eq!(visits(&g), 4);
            assert!(
                g.compare("[1,2] [3,0,5] => 0 [12,2] [2,0,5]", 1000, 1000)
                    .unwrap()
            );
            assert_eq!(visits(&g), 10);
        }
    }
    assert_eq!(seen.len(), 240);
}

#[test]
fn stale_length_and_cursor_refusals() {
    let refuse = |src: &str, msg: &str| {
        let m = checked(src);
        let e = Region::place_locals(&m, "pair_edit").err().unwrap();
        assert!(e.contains(msg), "{e}");
    };
    for (from, to, why) in [
        ("right.len<n", "n<right.len", "smaller length"),
        ("n=right.len", "n=left.len", "smaller length"),
        ("0..<n", "0..<left.len", "exact minimum"),
        ("  for i", "  n=right.len\n  for i", "exact minimum"),
        (
            "  for i in 0..<n",
            "  let wrong=left.len\n  for i in 0..<wrong",
            "exact minimum",
        ),
        (
            "    let l",
            "    n=right.len\n    let l",
            "unavailable scalar",
        ),
        (
            "left[i]=b",
            "left[i]=b\n    let extra=left[i]",
            "current index",
        ),
        ("right[i]=a", "right[i]=a\n    right[i]=b", "current index"),
        ("let r=right[i]", "let r=right[0]", "current index"),
        ("0..<n", "1..<n", "single view length"),
    ] {
        refuse(&PAIR.replace(from, to), why);
    }
    let overlap = PAIR.replace("tail_mut(k)", "take_mut(k)");
    let beam = lower_selection(&overlap).unwrap().0;
    let m = laser_ir::elaborate_k("region", &beam, &[], None).0;
    assert!(m.has_errors());
    assert!(
        Region::place_locals(&m, "pair_edit")
            .err()
            .unwrap()
            .contains("checked K")
    );
}

#[test]
fn copies_and_other_modes() {
    let src = PAIR.replace(
        "var n=left.len\n  if right.len<n: n=right.len",
        "var n=right.len\n  let bound=left.len\n  if n>bound: n=bound\n  else: n=right.len",
    );
    let m = checked(&src);
    let (mut g, _) = Region::place_locals(&m, "pair_edit").unwrap();
    assert!(g.compare("[1] [3,2] => 1 [12] [2,2]", 1000, 1000).unwrap());
    let m = checked(THREE);
    let (mut g, _) = Region::place_locals(&m, "offsets,next=x1").unwrap();
    assert!(
        g.compare("[1,3] [6,0,1] [2,4] 3 => 13 [3,6,1]", 1000, 1000)
            .unwrap()
    );
    let (p, _) = g.exact_candidate().unwrap();
    // Charging the first view against the third refuses [] [] [1].
    for (key, slot) in [(1, 4), (5, 5), (7, 6)] {
        let rate = |i| if i == slot { 8 } else { 0 };
        assert!(p.contains(&format!(
            "⟨{key},[(4, {}), (5, {}), (6, {})],[0,",
            rate(4),
            rate(5),
            rate(6)
        )));
    }
}

#[test]
fn ownership_is_checked_before_placement() {
    for args in [
        "first:starts,edit starts:,second:",
        "first:,edit starts:,second:starts",
    ] {
        let src = THREE.replace("first:,edit starts:,second:", args);
        let beam = lower_selection(&src).unwrap().0;
        let m = laser_ir::elaborate_k("region", &beam, &[], None).0;
        assert!(m.diagnostics.iter().any(|d| d.code == "LSR1003"));
        assert!(
            Region::place_locals(&m, "offsets")
                .err()
                .unwrap()
                .contains("checked K")
        );
    }
    let src = THREE.replace(
        "edit starts:,second:,base:",
        "edit starts:,second:first,base:",
    );
    let m = checked(&src);
    let (mut g, _) = Region::place_locals(&m, "offsets").unwrap();
    let sample = g
        .caller_sample("layout", "[1,2] [9,8] [5] 3 => 9 [3,5]")
        .unwrap();
    assert_eq!(sample.calls, 1);
}
