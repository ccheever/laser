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
