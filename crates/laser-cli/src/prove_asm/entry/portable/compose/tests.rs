//! @ref LLP 0049.017.011#checking-the-k-caller
use super::*;

const PAIR: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/crossing/entry/pair.lsrk"
));

fn module(source: &str) -> IrModule {
    let (k, _) = laser_syntax::compact::lower_selection(source).unwrap();
    let m = laser_ir::elaborate_k("inspect", &k, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

#[test]
fn order_and_layout_come_from_the_checked_caller() {
    let m = module(PAIR);
    let s = program(&m, "client", "choose").unwrap();
    // The second argument flows to left. Record expressions evaluate
    // back first and are returned in front/back layout order.
    assert!(s.contains("Compose.call [2] proc_choose [.u32 (.get 1), .u32 (.get 0)]"));
    assert!(s.contains("Compose.bind [4] [(.get 0)]"));
    assert!(s.contains("Compose.bind [5] [(.get 3)]"));
    assert!(s.contains("Compose.finish [(.get 5), (.get 4)]"));
    assert!(s.contains("8 4 [⟨[102, 114, 111, 110, 116], 0, 4⟩, ⟨[98, 97, 99, 107], 4, 4⟩]"));
    let swapped = PAIR.replace("back:a,front:diff", "back:diff,front:a");
    let t = program(&module(&swapped), "client", "choose").unwrap();
    assert!(t.contains("Compose.bind [4] [(.get 3)]"));
    assert!(t.contains("Compose.bind [5] [(.get 0)]"));
    assert_eq!(
        t.split("def proc_client").next(),
        s.split("def proc_client").next()
    );
}

#[test]
fn explicit_providers_and_collision_free_slots() {
    let m = module(PAIR);
    for names in ["", "unknown", "client", "choose,", "choose,choose"] {
        assert!(program(&m, "client", names).is_err());
    }
    assert_ne!(key("a_b"), key("a_5fb"));
    assert!(
        key("a'\nb.")
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    );
    assert!(field(LocalId(0), 0) > u128::from(u32::MAX));
    assert!(field(LocalId(u32::MAX), u32::MAX) > u128::from(u64::MAX));
    assert!(field(LocalId(0), u32::MAX) < field(LocalId(1), 0));
}

#[test]
fn unsupported_control_flow_and_argument_modes_do_not_disappear() {
    let looped = PAIR.replace(
        "  let diff=",
        "  var diff:u32=0\n  for i in 0..<a:\n    diff=",
    );
    assert!(
        program(&module(&looped), "client", "choose")
            .unwrap_err()
            .contains("supports direct calls")
    );
    let mut m = module(PAIR);
    let client = m.functions[1].id;
    let IrStmt::Call { callee, .. } = &mut m.functions[1].body[0] else {
        panic!()
    };
    *callee = client;
    assert!(
        program(&m, "client", "choose")
            .unwrap_err()
            .contains("acyclic")
    );
    let mut m = module(PAIR);
    let IrStmt::Call { args, .. } = &mut m.functions[1].body[0] else {
        panic!()
    };
    args[0].0 = ParamMode::InOut;
    assert!(
        program(&m, "client", "choose")
            .unwrap_err()
            .contains("argument")
    );
}

#[test]
fn cached_subgraphs_still_count_toward_the_path_limit() {
    let mut text = String::from(
        "@export_abi\npub fn base(n:u32)->u32:\n  facets no_gc, fuel\n  certify no_alloc\n  return n\n",
    );
    let mut prev = "base".to_owned();
    for i in 1..=31 {
        let name = format!("f{i}");
        writeln!(text,"fn {name}(n:u32)->u32:\n  facets no_gc, fuel\n  certify no_alloc\n  return {prev}(n:)\n").unwrap();
        prev = name;
    }
    // Visit the longest shared tail first, then reach it one level deeper.
    let call = "pub fn outer(n:u32)->u32:\n  facets no_gc, fuel\n  certify no_alloc\n  let x=f30(n:)\n  return f31(n:x)\n";
    let deep = module(&format!("{text}{call}"));
    assert!(
        program(&deep, "outer", "base")
            .unwrap_err()
            .contains("32 calls")
    );
    let short = module(&format!("{text}{}", call.replace("f31", "f30")));
    assert_eq!(
        program(&short, "outer", "base")
            .unwrap()
            .matches("abbrev proc_f30 ")
            .count(),
        1
    );
}
