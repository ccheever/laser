//! Exercise the lexical representation through the same Pilot as Beam.
use laser_ir::{IrModule, elaborate_source};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_syntax::compact::{self, Layout};

const QUEUE: &str = include_str!("../../../examples/fixed_queue.lsrk");

fn compiled(source: &str) -> IrModule {
    let beam = compact::lower(source).unwrap();
    let mut m = elaborate_source("test", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let rep = laser_verify::verify_module(&mut m);
    assert!(rep.certify_ok);
    assert!(rep.functions.iter().all(|f| f.certified_no_alloc));
    m
}

#[test]
fn bounded_push_rejects_full_and_clear_resets_only_the_prefix() {
    let m = compiled(QUEUE);
    let mut vm = PilotState::new(&m, 1_000_000);
    for n in [0, 1, 2, 255, 256, 257, 513] {
        for count in [0, 1, n, n + 1, n + 2] {
            let input: Vec<_> = (0..count).map(|i| Val::Int(i as i128 + 1)).collect();
            let mut buf = vec![Val::Int(91); n];
            let mut args = [Val::Slice(buf.clone()), Val::Slice(input.clone())];
            let len = n.min(count);
            assert_eq!(
                vm.eval_fn("drain", &mut args),
                ExecOutcome::Return(Val::Int(len as i128))
            );
            buf[..len].clone_from_slice(&input[..len]);
            assert_eq!(args, [Val::Slice(buf), Val::Slice(input)]);
        }
        let mut args = [Val::Slice(vec![Val::Int(9); n]), Val::Int(5), Val::Int(6)];
        let result = if n == 0 { 0 } else { 6 };
        assert_eq!(
            vm.eval_fn("recycle", &mut args),
            ExecOutcome::Return(Val::Int(result))
        );
        let mut expected = vec![Val::Int(9); n];
        if n > 0 {
            expected[0] = Val::Int(6);
        }
        assert_eq!(args[0], Val::Slice(expected));
    }
    for view in [Layout::Compact, Layout::Readable, Layout::Spaces] {
        assert_eq!(
            compact::lower(&compact::format(QUEUE, view).unwrap()).unwrap(),
            compact::lower(QUEUE).unwrap()
        );
    }
}

#[test]
fn clear_never_exposes_stale_values_and_dedent_releases_the_loan() {
    let src = "fn read(edit buf: Slice[u32]) -> u32:
  if buf.len>0:
    var q=buf.fixed_arena()
    let ok=q.push(42)
    q.clear()
    return q.at(0)
  return 0
";
    let m = compiled(src);
    let mut buf = [Val::Slice(vec![Val::Int(7)])];
    assert!(matches!(
        PilotState::new(&m, 100).eval_fn("read", &mut buf),
        ExecOutcome::Trap(PilotTrap::Bounds { .. })
    ));
    let after = src.replace(
        "    return q.at(0)\n  return 0",
        "  if buf.len>0: return buf[0]\n  return 0",
    );
    let m = compiled(&after);
    assert_eq!(
        PilotState::new(&m, 100).eval_fn("read", &mut buf),
        ExecOutcome::Return(Val::Int(42))
    );
}

#[test]
fn exclusive_backing_and_private_loan_cannot_be_forged() {
    let source = "fn f(edit buf: Slice[u32]) -> u32:
  var q=buf.fixed_arena()
  return q.len
";
    for bad in [
        "return buf.len",
        "buf[0]=42",
        "let alias=q",
        "return q",
        "let v=q.take(1)",
        "var moved: Arena[u32]=q",
        "var other=buf.fixed_arena()",
        "q.len=9",
        "let ok=true and q.push(7)",
        "let escape=q.at(0,1)",
    ] {
        let candidate = source.replace("return q.len", bad);
        assert!(compact::lower(&candidate).is_err(), "{bad}");
    }
    for src in [
        source.replace("edit buf", "buf"),
        source.replace("u32]", "u8]"),
        source.replace("var q", "let prior=buf.take(1)\n  var q"),
        QUEUE.replace("fn offer", "pub fn offer"),
        QUEUE.replace("edit queue: queue", "edit queue: slots"),
        QUEUE.replace("edit queue: queue", "queue: queue"),
        QUEUE.replace("edit queue: queue", "slots, 1"),
        QUEUE.replace("offer(edit queue: queue", "offer(edit other: queue"),
    ] {
        assert!(compact::lower(&src).is_err(), "{src}");
    }
}
