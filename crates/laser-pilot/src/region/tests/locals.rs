//! @ref LLP 0049.004#revision — test the numeric image without
//! consulting source tags, the allocator, opcode IR or display strings.
use super::*;

const BRAID: &str = include_str!("../../../../../examples/crossing/braid.lsrk");
const INTEGRATE: &str = include_str!("../../../../../examples/crossing/local/integrate.lsrk");

fn words(g: &Region<'_>) -> Vec<u32> {
    g.report.instructions.iter().map(|s| s.word).collect()
}

// Recover only the free choices from operand fields. The two required
// locations come from the test. No scratch may carry either value.
fn matches_words(ws: &[u32], a: u32, b: u32, scan: bool) -> bool {
    if ws.len() != if scan { 11 } else { 19 } {
        return false;
    }
    let n = ws[if scan { 2 } else { 0 }] & 31;
    let load = ws[if scan { 4 } else { 8 }];
    let base = (load >> 5) & 31;
    let w = load & 31;
    let out = if scan { b } else { ws[15] & 31 };
    let mut regs = vec![a, b, base, n, w];
    if !scan {
        regs.push(out);
    }
    if regs.iter().any(|r| *r >= 16) || regs.iter().enumerate().any(|(i, r)| regs[..i].contains(r))
    {
        return false;
    }
    let narrow = 0x53007c00 | (n << 5) | n;
    let dec = 0xf1000400 | (n << 5) | n;
    let read = 0xf9400000 | (base << 5) | w;
    let store = 0xf8008400 | (base << 5) | b;
    let sum = 0x8b000000 | (a << 16) | (b << 5) | b;
    let ret = 0xd65f03c0;
    if scan {
        ws == [
            0xd2800000 | a,
            0xd2800000 | b,
            narrow,
            0xb40000e0 | n,
            read,
            0x8b000000 | (w << 16) | (a << 5) | a,
            sum,
            store,
            dec,
            0x54ffff61,
            ret,
        ]
    } else {
        let seed = 0xf8408400 | (base << 5);
        ws == [
            narrow,
            0xb40001c0 | n,
            dec,
            0x54000180,
            seed | a,
            seed | b,
            dec,
            0x54000100,
            read,
            0xb4000100 | w,
            0xca000000 | (w << 16) | (a << 5) | a,
            sum,
            store,
            dec,
            0x54ffff41,
            0xd2800020 | out,
            ret,
            0xd2800000 | out,
            ret,
        ]
    }
}

#[test]
fn every_distinct_pair_changes_the_actual_producers_and_consumers() {
    for (scan, src, name, u, v, case) in [
        (
            false,
            BRAID,
            "braid",
            "a",
            "b",
            "[3,7,1,4,0,9] => 0 [3,7,9,15,0,9]",
        ),
        (
            true,
            INTEGRATE,
            "integrate",
            "velocity",
            "position",
            "[2,4,1] => 15 [2,8,15]",
        ),
    ] {
        let m = checked(src);
        let mut images = std::collections::BTreeSet::new();
        for a in 0..16 {
            for b in 0..16 {
                let spec = format!("{name},{u}=x{a},{v}=x{b}");
                let trial = Region::place_locals(&m, &spec);
                if a == b {
                    assert!(trial.err().unwrap().contains("both request"));
                    continue;
                }
                let (mut g, _) = trial.unwrap();
                if scan {
                    assert_eq!(g.outputs[0].0, b as usize);
                }
                let ws = words(&g);
                assert!(matches_words(&ws, a, b, scan), "{spec}");
                assert!(images.insert(ws));
                assert!(g.compare(case, 1000, 1000).unwrap());
            }
        }
        assert_eq!(images.len(), 240);
    }
}

#[test]
fn traces_respect_the_guard_and_untrusted_listings_can_lie() {
    let m = checked(BRAID);
    let (mut g, text) = Region::place_locals(&m, "braid,a=x9,b=x12").unwrap();
    for case in ["[] => 1 []", "[3] => 1 [3]"] {
        assert!(g.compare(case, 1000, 1000).unwrap());
    }
    assert!(
        g.report
            .instructions
            .iter()
            .filter(|s| s.memory.is_some())
            .all(|s| s.visits == 0)
    );
    assert!(g.compare("[3,4] => 1 [3,4]", 1000, 1000).unwrap());
    assert_eq!(g.report.instructions[4].visits, 1);
    assert_eq!(g.report.instructions[5].visits, 1);
    let wrong = text.replace("eor x.a", "add x.a");
    let mut drift = good(&m, &wrong);
    assert!(!matches_words(&words(&drift), 9, 12, false));
    assert!(
        drift
            .compare("[3,4,3]", 1000, 1000)
            .unwrap_err()
            .contains("Pilot")
    );
    let split = text.replace(
        "eor x.a, x.a, x.word",
        "eor x6, x.a, x.word\n    mov x7, #0\n    add x.a, x6, x7",
    );
    let mut shadow = good(&m, &split);
    assert!(shadow.compare("[3,4,3] => 1 [3,4,4]", 1000, 1000).unwrap());
    assert!(!matches_words(&words(&shadow), 9, 12, false));
    let mut stale = words(&g);
    stale[11] ^= 1 << 16;
    assert!(!matches_words(&stale, 9, 12, false));
}

fn refuse(source: &str, spec: &str, why: &str) {
    let m = checked(source);
    let err = Region::place_locals(&m, spec).err().unwrap();
    assert!(err.contains(why), "{spec}: {err}");
}

#[test]
fn reject_unavailable_or_impossible_requests() {
    for (req, reason) in [
        ("braid,a=x9,a=x10", "duplicate request"),
        ("braid,__t0=x8", "unknown source local"),
        ("braid,i=x7", "u64 local"),
        ("braid,data=x0", "u64 local"),
        ("braid,b=w2", "X register"),
        ("braid,a=x16", "unsupported register"),
        ("braid,b=x00", "invalid register"),
        ("braid,a=x2,", "expected local"),
        ("braid,old=x3", "unknown source local"),
        ("missing,a=x7", "unknown K function"),
    ] {
        refuse(BRAID, req, reason);
    }
    let unused = BRAID.replace("    if word", "    let stale=word\n    if word");
    refuse(&unused, "braid,stale=x11", "unused local");
    let shadow = BRAID
        .replace("    if word", "    let a=word\n    if word")
        .replace("    a=a^word\n", "")
        .replace("  var a=", "  let a=");
    refuse(&shadow, "braid,a=x11", "ambiguous local");
    refuse(&shadow, "braid", "ambiguous local");
    let mut locals = String::new();
    for i in 0..14 {
        locals += &format!("  var val{i}:u64={i}\n");
    }
    let many = INTEGRATE.replace("  for i", &format!("{locals}  for i"));
    refuse(&many, "integrate,velocity=x7", "no spills");
    refuse(
        &BRAID.replace("data[i]=b", "data[i-1]=b"),
        "braid",
        "current index",
    );
    refuse(
        &BRAID.replace("data[1]", "data[0]"),
        "braid",
        "consecutive seed",
    );
    refuse(&BRAID.replace("len<2", "len<1"), "braid", "seed guard");
    refuse(&BRAID.replace("b=b+%a", "b=b+a"), "braid", "unsupported");
    refuse(
        &BRAID.replace("a=a^word", "a=a|word"),
        "braid",
        "unsupported",
    );
}

#[test]
fn nested_rhs_reads_old_values_and_arguments_use_the_callers_environment() {
    let src = INTEGRATE
        .replace("return last+%delta", "return (delta+%last)^last")
        .replace(
            "last:velocity,delta:",
            "last:velocity,delta:delta+%position",
        );
    let m = checked(&src);
    for request in [
        "integrate,velocity=x1,position=x2",
        "integrate,velocity=x0,position=x4",
    ] {
        let (mut g, _) = Region::place_locals(&m, request).unwrap();
        // (v, position) = (2, 2), (10, 12), (23 ^ 10, 41).
        assert!(g.compare("[2,4,1] => 41 [2,12,41]", 1000, 1000).unwrap());
    }
    let plain = INTEGRATE.replace(
        "velocity=advance(last:velocity,delta:)",
        "velocity=(velocity+%delta)^velocity",
    );
    let m = checked(&plain);
    let (mut g, _) = Region::place_locals(&m, "integrate,velocity=x1").unwrap();
    assert!(g.compare("[2,4,1] => 7 [2,6,7]", 1000, 1000).unwrap());
}

#[test]
fn early_return_does_not_clobber_the_final_result_and_scalar_inputs_are_bound() {
    let src = "fn run(edit data:Slice[u64], seed:u64) -> u64:
  facets no_gc, fuel
  var pos=seed
  for i in 0..<data.len:
    let delta=data[i]
    if delta==0: return seed
    pos=pos+%delta
    data[i]=pos
  return pos
";
    let mut m = checked(src);
    let (mut g, listing) = Region::place_locals(&m, "run,pos=x4").unwrap();
    assert_ne!(g.outputs[0].0, 4);
    assert_eq!(words(&g), words(&good(&m, &listing)));
    for case in [
        "[] 7 => 7 []",
        "[2,0,5] 7 => 7 [9,0,5]",
        "[2,3] 7 => 12 [9,12]",
    ] {
        assert!(g.compare(case, 1000, 1000).unwrap());
    }
    m.functions[0].locals[1].mode = ParamMode::InOut;
    assert!(
        Region::place_locals(&m, "run")
            .err()
            .unwrap()
            .contains("input u64s")
    );
    refuse(
        &src.replace("    data[i]=pos", "    data[i]=pos\n    let seed=i"),
        "run",
        "ambiguous local",
    );
    refuse(
        &src.replace("    data[i]=pos", "    data[i]=pos\n    let data=i"),
        "run",
        "ambiguous local",
    );
    let mut m = checked(INTEGRATE);
    m.functions[0].locals[0].mode = ParamMode::InOut;
    assert!(
        Region::place_locals(&m, "integrate")
            .err()
            .unwrap()
            .contains("helper inputs")
    );
}

#[test]
fn read_only_scan_uses_one_load_and_keeps_input_order() {
    let source = "fn scan(seed:u64, data:Slice[u64]) -> u64:
  facets no_gc, fuel
  var total=seed
  for i in 0..<data.len:
    let item=data[i]
    total=total+%item
  return total
";
    let mut m = checked(source);
    let (mut g, text) = Region::place_locals(&m, "scan,total=x3").unwrap();
    assert_eq!(words(&g), words(&good(&m, &text)));
    for case in [
        "1 [] => 1",
        "2 [1,4,6] => 13",
        "1 [18446744073709551615] => 0",
    ] {
        assert!(g.compare(case, 1000, 1000).unwrap());
    }
    m.functions[0].locals[1].mode = ParamMode::InOut;
    assert!(
        Region::place_locals(&m, "scan")
            .err()
            .unwrap()
            .contains("stream mode")
    );
}
