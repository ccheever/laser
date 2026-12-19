//! @ref LLP 0049.010.000#an-index-returned-by-a-sibling — experiment
//! on the same modules used for replay and native emission.
use super::Trial;
use laser_ir::{FnId, IrStmt};
use laser_verify::{
    ClauseVerdict, build_module_lsrw_with_diags, find_lean_check_bin, run_lean_check,
};

const PICK: &str = "pub fn clamp(i,n:u32)->u32:
  facets no_gc
  certify no_alloc
  requires n>0
  ensures result<n
  if i<n: return i
  return 0
";

const READ: &str = r#"from "parts.lsrk" import clamp

@export_abi
pub fn read_cell(data:Slice[u32],i:u32)->u32:
  facets no_gc
  certify no_alloc, bounds_eliminated
  if data.len==0: return 0
  let idx=clamp(i:,n:data.len)
  return data[idx]
"#;

#[derive(Debug, PartialEq)]
struct Evidence {
    provider: ClauseVerdict,
    requires: bool,
    bounds: bool,
}

fn inspect(provider: &str, caller: &str) -> Evidence {
    let t = Trial::new("imported-bound");
    t.write("parts.lsrk", provider);
    t.write("root.lsrk", caller);
    let mut graph = laser_ir::load_k_program(&t.0.join("root.lsrk")).unwrap();
    assert!(!graph.has_errors(), "{:?}", graph.diagnostics);
    graph.resolve_contract_calls();
    let [leaf, client] = graph.modules.as_slice() else {
        panic!("expected a single dependency")
    };
    assert!(leaf.functions[0].export_abi);
    let [caller, private] = client.functions.as_slice() else {
        panic!("expected one resolved import")
    };
    assert!(!private.is_pub && !private.export_abi);
    assert_eq!(private.id, FnId(1));
    assert!(caller.body.iter().any(|s| matches!(
        s,
        IrStmt::Call {
            callee: FnId(1),
            ..
        }
    )));
    let alternate = laser_emit_c::emit_module(
        client,
        laser_emit_c::EmitOptions {
            static_internal: false,
            ..Default::default()
        },
    );
    assert!(
        alternate
            .c_source
            .contains("static uint32_t laser___kContract")
    );
    let (witness, total, table) = build_module_lsrw_with_diags(client, "import", "trial");
    assert_eq!(total, 2);
    t.write("copy.lsrw", &witness);
    let checker = find_lean_check_bin().unwrap();
    let mask = run_lean_check(&checker, &t.0.join("copy.lsrw"), total, None).unwrap();
    assert_eq!(mask.fn_masks.len(), 2);
    assert!(mask.fn_masks.iter().all(|f| f.cutpoints_ok));
    let approved = |kind| {
        let mut sites = table
            .sites
            .values()
            .filter(|s| s.fn_id == 0 && s.site_kind == kind);
        let site = sites.next().unwrap();
        assert!(sites.next().is_none());
        let row = mask.fn_masks.iter().find(|r| r.fn_id == 0).unwrap();
        row.approved_sites.contains(&site.site_id)
    };
    Evidence {
        provider: table.clause_verdict(&mask, 1, 0),
        requires: approved("call_requires"),
        bounds: approved("bounds_check"),
    }
}

#[test]
fn importing_a_guarded_index_requires_the_right_contract_on_both_sides() {
    use ClauseVerdict::{Proved, Unproved};
    let good = Evidence {
        provider: Proved,
        requires: true,
        bounds: true,
    };
    assert_eq!(inspect(PICK, READ), good);
    // Identical body, insufficient guarantee even for a nonempty view.
    assert_eq!(
        inspect(&PICK.replace("result<n", "result<=n"), READ),
        Evidence {
            bounds: false,
            ..good
        }
    );
    // Identical interface, wrong fallback outside the live range.
    assert_eq!(
        inspect(&PICK.replace("return 0", "return n"), READ),
        Evidence {
            provider: Unproved,
            requires: true,
            bounds: false
        }
    );
    assert_eq!(
        inspect(PICK, &READ.replace("  if data.len==0: return 0\n", "")),
        Evidence {
            provider: Proved,
            requires: false,
            bounds: false
        }
    );
    // With both actuals positive, exchanging them preserves the
    // requirement but loses the bound in units of this particular view.
    let guarded = READ.replace("  let idx", "  if i==0: return 0\n  let idx");
    assert_eq!(inspect(PICK, &guarded), good);
    assert_eq!(
        inspect(PICK, &guarded.replace("i:,n:data.len", "i:data.len,n:i")),
        Evidence {
            provider: Proved,
            requires: true,
            bounds: false
        }
    );
}

fn build(t: &Trial, extra: &[&str], ok: bool) -> String {
    let mut args = vec![
        "build",
        "root.lsrk",
        "--lean",
        "--release",
        "--emit-abi",
        "out",
        "--static-lib",
        "lib.a",
        "--json",
    ];
    args.extend_from_slice(extra);
    t.run(super::LASER, &args, ok)
}

fn generated(t: &Trial, file: &str) -> String {
    std::fs::read_to_string(t.0.join("out").join(file)).unwrap()
}

fn host(t: &Trial, expected: u32, third: u32) {
    t.write(
        "host.c",
        r#"#include "root.h"
#include "parts.h"
int main(void) {
    const uint32_t words[] = {19, 47, 83};
    uint32_t x = 99;
    if (laser_clamp(0,0,&x)!=LASER_TRAP_CONTRACT || x!=99) return 1;
    if (laser_read_cell((LaserSliceU32){words,0},1,&x) || x!=0) return 2;
    if (laser_read_cell((LaserSliceU32){words,2},1,&x) || x!=EXPECTED) return 3;
    if (laser_read_cell((LaserSliceU32){words,2},UINT32_MAX,&x) || x!=19) return 4;
    if (laser_read_cell((LaserSliceU32){words,3},2,&x) || x!=THIRD) return 5;
    return 0;
}
"#,
    );
    t.run(
        "clang",
        &[
            "-std=c11",
            "-Iout",
            "host.c",
            "lib.a",
            &format!("-DEXPECTED={expected}"),
            &format!("-DTHIRD={third}"),
            "-o",
            "probe",
        ],
        true,
    );
    t.run("./probe", &[], true);
}

#[test]
fn public_guards_and_force_all_survive_private_resolution() {
    let t = Trial::new("contract-guards");
    t.write("parts.lsrk", PICK);
    t.write("root.lsrk", READ);
    let verify = |ok| {
        t.run(
            super::LASER,
            &["verify", "root.lsrk", "--lean", "--json"],
            ok,
        )
    };
    assert!(verify(true).contains(r#""lean_approved_sites":2"#));
    assert!(build(&t, &[], true).contains(r#""lean_approved":2"#));
    let c = generated(&t, "root.c");
    assert!(c.contains("static uint32_t laser___kContract"));
    assert!(!c.contains("LASER_TRAP_"));
    assert!(!generated(&t, "root.h").contains("__kContract"));
    assert!(generated(&t, "parts.c").contains("LASER_TRAP_CONTRACT"));
    let symbols = t.run("nm", &["-g", "lib.a"], true);
    assert!(!symbols.contains("__kContract"));
    assert_eq!(symbols.matches("laser_clamp").count(), 1);
    host(&t, 47, 83);
    build(&t, &["--batch-lean=1", "--force-all-checks"], true);
    let forced = generated(&t, "root.c");
    assert!(forced.contains("LASER_TRAP_BOUNDS") && forced.contains("LASER_TRAP_CONTRACT"));
    host(&t, 47, 83);
    t.write("root.lsrk", &READ.replace("bounds_eliminated", "no_trap"));
    verify(true);
    build(&t, &[], true);
    t.write("root.lsrk", READ);
    // The caller's private copy still passes. Only the original module
    // knows about this function. Replay must reject it on warm hits.
    t.write(
        "parts.lsrk",
        &format!("{PICK}\nfn spare(x:u32)->u32:\n  ensures result==x\n  return 0\n"),
    );
    for flags in [&[][..], &["--batch-lean=1"][..]] {
        let err = build(&t, flags, false);
        assert!(
            err.contains("parts.lsrk: spare failed ensures #1 (K line 10)"),
            "{err}"
        );
    }
    // Warm failures must not trust the old interface or provider.
    t.write("parts.lsrk", &PICK.replace("result<n", "result<=n"));
    assert!(verify(false).contains("bounds_eliminated"));
    build(&t, &["--batch-lean"], false);
    t.write("parts.lsrk", &PICK.replace("return 0", "return n"));
    let err = verify(false);
    assert!(
        err.contains(r#""module":"parts","fn":"clamp","clause":1,"status":"Unproved""#),
        "{err}"
    );
    for flags in [&[][..], &["--batch-lean"][..]] {
        let err = build(&t, flags, false);
        assert!(
            err.contains("parts.lsrk: clamp failed ensures #1 (K line 5)"),
            "{err}"
        );
    }
    let text = t.run(super::LASER, &["verify", "root.lsrk", "--explain"], false);
    assert!(text.contains("__kContract5_parts_clamp (line 8:"), "{text}");
}

#[test]
fn diamond_rebuilds_all_consumers_after_private_edit() {
    let t = Trial::new("contract-diamond");
    let provider = format!(
        "{}\n{}",
        PICK.replace("pub fn clamp", "fn local_pick"),
        PICK.replace("if i<n: return i\n  return 0", "return local_pick(i:,n:)")
    );
    t.write("parts.lsrk", &provider);
    for (name, actual) in [("left", "i"), ("right", "0")] {
        t.write(
            &format!("{name}.lsrk"),
            &format!(
                r#"from "parts.lsrk" import clamp
fn choose(i,n:u32)->u32:
  facets no_gc
  certify no_alloc
  requires n>0
  ensures result<n
  return clamp(i:{actual},n:)

pub fn {name}(i,n:u32)->u32:
  facets no_gc
  certify no_alloc
  requires n>0
  ensures result<n
  return choose(i:,n:)
"#
            ),
        );
    }
    let root = READ
        .replace(
            "from \"parts.lsrk\" import clamp",
            "from \"left.lsrk\" import left\nfrom \"right.lsrk\" import right",
        )
        .replace(
            "let idx=clamp",
            "if i>1:\n    let other=right(i:,n:data.len)\n    return data[other]\n  let idx=left",
        );
    t.write("root.lsrk", &root);
    t.run(super::LASER, &["verify", "root.lsrk", "--json"], true);
    build(&t, &["--batch-lean"], true);
    let c = generated(&t, "root.c");
    assert!(c.contains("_left_choose") && c.contains("_right_choose"));
    assert_eq!(
        c.matches("static uint32_t laser___kContract5_parts_clamp(")
            .count(),
        2
    );
    assert!(!c.contains("LASER_TRAP_BOUNDS"));
    host(&t, 47, 19);
    assert!(build(&t, &[], true).contains(r#""cache_hits":4"#));
    let files = ["parts.c", "left.c", "right.c", "root.c"];
    let before = files.map(|name| generated(&t, name));
    t.write(
        "parts.lsrk",
        &provider.replace("if i<n: return i", "if i<n: return 0"),
    );
    let edit = build(&t, &[], true);
    assert!(edit.contains(r#""cache_hits":0"#), "{edit}");
    for (file, old) in files.into_iter().zip(before) {
        let new = generated(&t, file);
        let interface = |s: &str| s.split("lsri_hash=").nth(1).unwrap()[..64].to_string();
        assert_eq!(interface(&old), interface(&new));
        assert_ne!(old, new, "{file}");
    }
    host(&t, 19, 19);
}

#[test]
fn resolution_is_bounded_and_transactional() {
    let t = Trial::new("contract-fallback");
    let probe = |source: &str, caller: &str| {
        t.write("parts.lsrk", source);
        t.write("root.lsrk", caller);
        let mut g = laser_ir::load_k_program(&t.0.join("root.lsrk")).unwrap();
        assert!(
            !g.has_errors(),
            "{:?} {:?}",
            g.diagnostics,
            g.modules[0].diagnostics
        );
        g.resolve_contract_calls();
        g.modules.pop().unwrap().functions.len()
    };
    assert_eq!(probe(PICK, &READ.replace(", bounds_eliminated", "")), 1);
    let rom = format!(
        r#"const LOOKUP: Slice[u8]=b"\x00"
{}"#,
        PICK.replace("return 0", "return as_u32(LOOKUP[0])")
    );
    assert_eq!(probe(&rom, READ), 1);
    let mut chain = String::new();
    for k in 0..64 {
        let call = if k == 0 {
            "return 0".to_string()
        } else {
            format!("return step{}(i:,n:)", k - 1)
        };
        chain += &PICK
            .replace("pub fn clamp", &format!("fn step{k}"))
            .replace("if i<n: return i\n  return 0", &call);
    }
    let caller = |last| {
        PICK.replace(
            "if i<n: return i\n  return 0",
            &format!("return step{last}(i:,n:)"),
        )
    };
    assert_eq!(probe(&format!("{chain}{}", caller(62)), READ), 65);
    assert_eq!(probe(&format!("{chain}{}", caller(63)), READ), 1);

    // Separate callers with two admissible closures must not starve
    // each other. The second must pay the full cost of a shared prefix.
    let second = READ
        .split_once("@export_abi")
        .unwrap()
        .1
        .replace("read_cell", "other")
        .replace("clamp(", "pick(");
    let (imports, first) = READ.split_once("@export_abi").unwrap();
    let imports = imports.replace("import clamp", "import clamp, pick");
    let independent = PICK.replace("clamp", "pick");
    for clients in [format!("{first}{second}"), format!("{second}{first}")] {
        let root = format!("{imports}{clients}");
        assert_eq!(
            probe(&format!("{chain}{}{independent}", caller(62)), &root),
            67
        );
        let large = caller(63).replace("clamp", "pick");
        assert_eq!(probe(&format!("{chain}{}{large}", caller(62)), &root), 66);
        let fresh = caller(63);
        assert_eq!(probe(&format!("{chain}{fresh}{independent}"), &root), 3);
    }
}

#[test]
fn cycles_and_oversize_bodies_stay_opaque() {
    let t = Trial::new("contract-limits");
    let helper = PICK.replace("pub fn clamp", "fn keep");
    let call = PICK.replace("return 0", "return keep(i:,n:)");
    t.write("parts.lsrk", &format!("{helper}{call}"));
    t.write("root.lsrk", READ);
    let original = laser_ir::load_k_program(&t.0.join("root.lsrk")).unwrap();
    assert!(!original.has_errors());
    let mut cycle = original.clone();
    let mut changed = false;
    for s in &mut cycle.modules[0].functions[1].body {
        if let IrStmt::Call { callee, .. } = s {
            *callee = FnId(1);
            changed = true;
        }
    }
    assert!(changed);
    cycle.resolve_contract_calls();
    assert_eq!(cycle.modules[1].functions.len(), 1);
    let mut big = original;
    let f = &mut big.modules[0].functions[0];
    f.body = vec![f.body[0].clone(); 2049];
    big.resolve_contract_calls();
    assert_eq!(big.modules[1].functions.len(), 1);
}

#[test]
fn depth_counts_a_shared_helper_on_the_longer_arm() {
    let t = Trial::new("contract-depth");
    // clamp visits inner directly, then reaches it again through middle.
    // Each half is independently small. Together they exceed depth 96.
    let inner = PICK.replace("pub fn clamp", "fn inner");
    let middle = PICK
        .replace("clamp", "middle")
        .replace("if i<n: return i\n  return 0", "return inner(i:,n:)");
    let outer = PICK
        .replace("return i", "return inner(i:,n:)")
        .replace("return 0", "return middle(i:,n:)");
    t.write("parts.lsrk", &format!("{inner}{middle}{outer}"));
    let (_, read) = READ.split_once("@export_abi").unwrap();
    let other = read
        .replace("read_cell", "read_other")
        .replace("clamp", "middle");
    for functions in [format!("{read}{other}"), format!("{other}{read}")] {
        t.write(
            "root.lsrk",
            &format!("from \"parts.lsrk\" import clamp, middle\n{functions}"),
        );
        let mut g = laser_ir::load_k_program(&t.0.join("root.lsrk")).unwrap();
        assert!(!g.has_errors(), "{:?}", g.diagnostics);
        let IrStmt::If { cond, span, .. } = g.modules[0].functions[0].body[0].clone() else {
            unreachable!()
        };
        for helper in &mut g.modules[0].functions[..2] {
            for _ in 0..50 {
                helper.body = vec![IrStmt::If {
                    cond: cond.clone(),
                    then_body: std::mem::take(&mut helper.body),
                    else_body: vec![],
                    span,
                }];
            }
        }
        g.resolve_contract_calls();
        assert_eq!(g.modules[1].functions.len(), 2);
    }
}

#[test]
fn failed_import_rolls_back_private_callees_and_preserves_earlier_sites() {
    let t = Trial::new("contract-rollback");
    let helper = PICK.replace("pub fn clamp", "fn nested");
    let bad = PICK.replace("clamp", "bad").replace(
        "if i<n: return i\n  return 0",
        "let k=nested(i:,n:)\n  if k<n: return k\n  return as_u32(ROM[0])",
    );
    t.write(
        "parts.lsrk",
        &format!("const ROM: Slice[u8]=b\"\\x00\"\n{PICK}{helper}{bad}"),
    );
    let (_, other) = READ.split_once("@export_abi").unwrap();
    let root = READ.replace("import clamp", "import clamp, bad")
        + &other.replace("read_cell", "other").replace("clamp", "bad");
    let measure = |client: &str| {
        t.write("root.lsrk", client);
        let mut g = laser_ir::load_k_program(&t.0.join("root.lsrk")).unwrap();
        assert!(!g.has_errors(), "{:?}", g.diagnostics);
        g.resolve_contract_calls();
        let m = &g.modules[1];
        assert_eq!(m.functions.len(), 3);
        assert_eq!(m.functions[2].name, "__kContract5_parts_clamp");
        assert!(
            m.functions[1]
                .body
                .iter()
                .any(|s| matches!(s,IrStmt::BuiltinCall{name,..} if name=="__modcall_bad"))
        );
        laser_ir::collect_module_site_ids(m)
    };
    let baseline = root
        .replacen("certify no_alloc, bounds_eliminated", "certify no_alloc", 2)
        .replacen("certify no_alloc", "certify no_alloc, bounds_eliminated", 1);
    assert_eq!(measure(&root), measure(&baseline));
}
