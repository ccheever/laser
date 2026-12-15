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
        source.replace("u32]", "u64]"),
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

// @ref LLP 0044.001#nonempty-input — every prefix is observable,
// including the byte left in backing storage by a clear.
const BYTE_QUEUE: &str = "fn offer_byte(edit queue:FixedArena[u8], value:u8) -> bool:
  facets no_gc
  certify no_alloc
  return queue.push(value)

pub fn apply(edit dst:Slice[u8], ops:Slice[u8]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  var q:FixedArena[u8]=dst.fixed_arena()
  var status:u32=0
  for i in 0..<ops.len:
    let x=ops[i]
    if x==0:
      q.clear()
    else:
      let ok=offer_byte(edit queue:q,value:x)
      if not ok: status=status|(1<<i)
  return (status<<8)|q.len

pub fn cleared(edit dst:Slice[u8]) -> u8:
  var q=dst.fixed_arena()
  let ok=q.push(9)
  q.clear()
  return q[0]
";

#[test]
fn byte_cursor_exhaustive_small_sequences_and_mixed_helpers() {
    let source = format!("{QUEUE}\n{BYTE_QUEUE}").replace("\t", "  ");
    let beam = compact::lower(&source).unwrap();
    let m = laser_ir::elaborate_k("queue", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut pilot = PilotState::new(&m, 10_000_000);
    for cap in 0..=4 {
        for count in 0..=5 {
            for mut pattern in 0..3usize.pow(count) {
                let mut steps = Vec::new();
                let mut bytes = vec![99u8; cap];
                let mut len = 0;
                let mut refused = 0;
                for i in 0..count {
                    let byte = [0, 1, 255][pattern % 3];
                    pattern /= 3;
                    steps.push(byte);
                    if byte == 0 {
                        len = 0;
                    } else if len == cap {
                        refused |= 1usize << i;
                    } else {
                        bytes[len] = byte;
                        len += 1;
                    }
                }
                let mut args = [Val::Bytes(vec![99; cap]), Val::Bytes(steps.clone())];
                let want = ExecOutcome::Return(Val::Int(((refused << 8) | len) as i128));
                assert_eq!(pilot.eval_fn("apply", &mut args), want, "{cap} {steps:?}");
                assert_eq!(args, [Val::Bytes(bytes), Val::Bytes(steps)]);
            }
        }
    }
    assert!(matches!(
        pilot.eval_fn("cleared", &mut [Val::Bytes(vec![0])]),
        ExecOutcome::Trap(PilotTrap::Bounds { .. })
    ));
}

#[test]
fn byte_cursor_rejects_wrong_helper_backing_and_escape() {
    for bad in [
        BYTE_QUEUE.replacen("FixedArena[u8]", "FixedArena[u32]", 1),
        BYTE_QUEUE.replace("q:FixedArena[u8]", "q:FixedArena[u32]"),
        BYTE_QUEUE.replace("var q:", "let alias=dst.take(1)\n  var q:"),
        BYTE_QUEUE.replace("var status:u32=0", "var status:u32=dst.len"),
        BYTE_QUEUE.replace("var status:u32=0", "let data=q\n  var status:u32=0"),
        BYTE_QUEUE.replace("offer_byte", "__kfa_push_u8"),
    ] {
        assert!(compact::lower(&bad).is_err(), "{bad}");
    }
}
