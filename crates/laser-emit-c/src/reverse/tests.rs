use laser_syntax::compact::{Layout, format, lower_selection};
const EXAMPLE: &str = include_str!("../../../../examples/ibex3/bytecode/sweep.lsrk");

fn generate(k: &str, check: bool) -> Result<String, String> {
    let (beam, v) = lower_selection(k)?;
    let m = laser_ir::elaborate_k("example", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    crate::emit_assembly(&m, &v, "arm64", check, Default::default()).map(|b| b.c_source)
}

#[test]
fn independent_step_rejects_disagreements() {
    let result = generate(EXAMPLE, false).unwrap();
    assert!(result.contains(".inst 0xb4000204"));
    assert!(result.contains(".inst 0x54fffe41"));
    assert!(result.contains(".inst 0xd65f03c0"));
    assert!(generate(EXAMPLE, true).is_err());
    for (from, to) in [
        ("cbz x4", "cbz x2"),
        ("b.ne row", "b.ne done"),
        ("subs x4, x4, #1", "subs x4, x4, #2"),
        ("q4, q5, [x0", "q4, q4, [x0"),
        ("q4, q5, [x0", "q4, q5, [x2"),
        ("[x3, #-32]!", "[x3, #-32]"),
        ("stp q0, q1, [x2", "stp q0, q1, [x1"),
        ("stp q4, q5, [x3]", "stp q4, q5, [x3, #-32]!"),
        ("stp q4, q5", "stp q5, q4"),
        ("bic v4.16b, v0", "bic v4.16b, v8"),
        ("bic v4.16b, v0", "bic v4.16b, v16"),
        ("orr v2.16b, v2", "orr v2.16b, v1"),
        ("hi>uses.len", "hi>defs.len"),
        ("((hi-lo)&3)", "((hi-lo)&1)"),
        ("State(p:a,q:b", "State(p:b,q:a"),
        ("var p=a", "var p=b"),
        ("while i>lo", "while i>=lo"),
        ("i=i-4", "i=i-3"),
        ("uses[i+2]", "uses[i+3]"),
        ("uses[i+2]", "uses[i+4]"),
        ("after[i+1]=m1", "after[i+1]=m0"),
        ("incoming[i+3]=s", "incoming[i+3]=r"),
        ("x=x|", "x=x^"),
        ("State(p:,q:", "State(p:q,q:p"),
    ] {
        assert!(EXAMPLE.contains(from));
        assert!(
            generate(&EXAMPLE.replacen(from, to, 1), false).is_err(),
            "{from} -> {to}"
        );
    }
}

#[test]
fn reject_incomplete_or_excess_state_and_memory() {
    for (old, new) in [
        ("a,b,c,d,e,f,g,h:u64", "a,b,c,d,e,f,g:u64"),
        ("a,b,c,d,e,f,g,h:u64", "a,b,c,d,e,f,g,h,j,k:u64"),
        ("defs,uses:Slice", "defs,uses,extra:Slice"),
    ] {
        // Isolate the private signature from errors in callers.
        let (sample, _) = EXAMPLE.split_once("@export_abi").unwrap();
        let bad = sample.replacen(old, new, 1);
        assert_ne!(bad, sample);
        let error = lower_selection(&bad).unwrap_err();
        assert!(error.contains("reverse needs"), "{new}: {error}");
    }
}

#[test]
fn different_kernel_and_count_register() {
    let src = r#"record Fold:
  a:u64
  b:u64

fn fold(ids:Slice[u64],lo,hi:u32,p,q:u64)->Fold:
  unsafe asm arm64 reverse "cbz x1, done" "row:" "sub x1, x1, #1" "ldp q16, q17, [x0, #-32]" "sub x0, x0, #32" "eor v0.16b, v0.16b, v16.16b" "orr v0.16b, v0.16b, v17.16b" "cbnz x1, row" "done:" "ret"
  facets no_gc, fuel
  if lo>hi: return Fold(a:p,b:q)
  if hi>ids.len: return Fold(a:p,b:q)
  if ((hi-lo)&3)!=0: return Fold(a:p,b:q)
  var a=p
  var b=q
  var i=hi
  while i>lo:
    i=i-4
    a=(a^ids[i])|ids[i+2]
    b=(b^ids[i+1])|ids[i+3]
  return Fold(a:,b:)
"#;
    assert!(generate(src, false).unwrap().contains(".inst 0xb5"));
    for source in [EXAMPLE, src] {
        for mode in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let rendered = format(source, mode).unwrap();
            assert_eq!(
                lower_selection(source).unwrap(),
                lower_selection(&rendered).unwrap()
            );
        }
    }
}

const JOIN: &str = include_str!("../../../../examples/ibex3/bytecode/join.lsrk");
#[test]
fn indexed_loop() {
    let s = generate(JOIN, false).unwrap();
    assert!(s.contains(".inst 0xb4000345"));
}

#[test]
fn indexed_loop_binds_both_paths() {
    for (from, to) in [
        ("indexed incoming", "indexed after"),
        ("graph:Slice[u32]", "edit graph:Slice[u32]"),
        ("if hi>graph.len", "if hi>defs.len"),
        ("let marker=graph[i+1]", "let marker=graph[i+2]"),
        ("if marker!=", "if offset!="),
        ("marker!=0xffffffff", "marker!=0xfffffffe"),
        ("offset>>2", "offset>>1"),
        ("target<(incoming.len", "target<=(incoming.len"),
        ("target<(incoming.len", "target<(after.len"),
        ("let j=target<<2", "let j=target<<1"),
        ("p=p|incoming[j]", "p=p|incoming[j+1]"),
        ("p=p|incoming[j]", "p=p|after[j]"),
        ("p=p|incoming[j]", "incoming[j]=p"),
        ("p=p|incoming[j]", "i=lo"),
        ("p=p|incoming[j]", "p=p^incoming[j]"),
        ("w9, w10, [x4", "w9, w9, [x4"),
        ("[x4, #-16]!", "[x3, #-16]!"),
        ("cmn w10", "cmn w9"),
        ("b.eq common", "b.ne common"),
        ("lsr w9, w9, #2", "lsr w9, w10, #2"),
        ("cmp w9, w7", "cmp w9, w6"),
        ("b.hs common", "b.hi common"),
        ("x10, x6, x9", "x10, x2, x9"),
        ("lsl #5", "lsl #3"),
        ("q17, [x10]", "q17, [x9]"),
        ("q16, q17", "q16, q16"),
        ("q16, q17", "q17, q16"),
        ("orr v0.16b, v0.16b, v16", "orr v0.16b, v0.16b, v17"),
        (
            "common:\" \"ldp q4",
            "ldp q4, q5, [x0, #-32]!\" \"common:\" \"ldp q4",
        ),
        ("bic v4.16b, v0.16b", "bic v4.16b, v16.16b"),
        ("ldp w9", "stp q0, q1, [x2, #-32]!\" \"ldp w9"),
    ] {
        assert!(JOIN.contains(from));
        let bad = JOIN.replacen(from, to, 1);
        // A private helper's signature must also match the typed caller.
        let src = bad.split_once("@export_abi").unwrap().0;
        assert!(generate(src, false).is_err(), "{from} -> {to}");
    }
    let swapped = JOIN
        .replace("let offset=graph[i]", "let marker=graph[i]")
        .replace("let marker=graph[i+1]", "let offset=graph[i+1]")
        .replace("ldp w9, w10", "ldp w10, w9");
    for layout in [Layout::Compact, Layout::Readable, Layout::Spaces] {
        let src = format(&swapped, layout).unwrap();
        assert!(generate(&src, false).unwrap().contains(".inst 0x29fe248a"));
    }
}
