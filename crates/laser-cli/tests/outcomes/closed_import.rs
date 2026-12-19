//! @ref LLP 0049.010.000#an-index-returned-by-a-sibling — experiment
//! on two real K modules. Never export this proof copy's check mask.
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

// This fixture has one function per file, one scalar import and no
// local calls. Keep the actual arguments, the guard, the assignment
// and the downstream load. Change only the resolution of that edge.
fn inspect(provider: &str, caller: &str) -> Evidence {
    let t = Trial::new("imported-bound");
    t.write("parts.lsrk", provider);
    t.write("root.lsrk", caller);
    let graph = laser_ir::load_k_program(&t.0.join("root.lsrk")).unwrap();
    assert!(!graph.has_errors(), "{:?}", graph.diagnostics);
    let [leaf, client] = graph.modules.as_slice() else {
        panic!("expected a single dependency")
    };
    let [import] = client.imported_fns.as_slice() else {
        panic!("expected exactly one import")
    };
    assert_eq!(leaf.functions.len(), 1);
    assert_eq!(client.functions.len(), 1);
    let target = leaf.imported_target(import).unwrap();
    assert_eq!(target.id, FnId(0));
    assert_eq!(target.ensures.len(), 1);
    let mut copy = client.clone();
    copy.imported_fns.clear();
    let f = &mut copy.functions[0];
    f.id = FnId(1);
    let mut calls = 0;
    for stmt in &mut f.body {
        if let IrStmt::BuiltinCall {
            dst: Some(dst),
            name,
            args,
            on_err_drops,
            span,
            ..
        } = stmt
        {
            assert!(on_err_drops.is_empty());
            assert_eq!(name.strip_prefix("__modcall_"), Some(import.name.as_str()));
            assert_eq!(args.len(), import.params.len());
            for ((mode, arg), (_, expected, ty, _)) in args.iter().zip(&import.params) {
                assert_eq!((*mode, arg.ty()), (*expected, *ty));
            }
            *stmt = IrStmt::Call {
                dst: Some(*dst),
                callee: target.id,
                args: args.clone(),
                is_try: false,
                on_err_drops: vec![],
                requires_unchecked: false,
                site_id: u32::MAX,
                span: *span,
            };
            calls += 1;
        }
    }
    assert_eq!(calls, 1);
    copy.functions.insert(0, target.clone());
    laser_ir::assign_site_ids(&mut copy);
    let (witness, total, table) = build_module_lsrw_with_diags(&copy, "import", "trial");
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
            .filter(|s| s.fn_id == 1 && s.site_kind == kind);
        let site = sites.next().unwrap();
        assert!(sites.next().is_none());
        let row = mask.fn_masks.iter().find(|r| r.fn_id == 1).unwrap();
        row.approved_sites.contains(&site.site_id)
    };
    Evidence {
        provider: table.clause_verdict(&mask, 0, 0),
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
