//! @ref LLP 0043.000#independent-tests — expected values are computed outside K.
use super::{LASER, Trial};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::fmt::Write;

// Check the offset before checking the window. In particular MAX+1
// overflows even when an empty window would otherwise fit at zero.
fn answer(a: &[u8], b: &[u8], start: u32, delta: u32) -> Result<bool, u8> {
    let offset = start.checked_add(delta).ok_or(2)? as usize;
    let rest = a.get(offset..).ok_or(1)?;
    Ok(rest.get(..b.len()).ok_or(1)? == b)
}

#[test]
fn small_windows_and_first_failure() {
    let t = Trial::new("answers");
    let mut src = String::from(
        r#"@export_abi
pub fn matches(a,b:Slice[u8],start,delta:u32) -> bool:
  facets no_gc
  return a.eq_at(start+delta,b)

pub fn test_answers() -> bool:
"#,
    );
    let beam = laser_syntax::compact::lower(&format!("{src}  return true\n")).unwrap();
    let m = laser_ir::elaborate_k("decision", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut pilot = PilotState::new(&m, 1_000_000);
    let mut native =
        String::from("#include \"decision.h\"\n#include <assert.h>\nint main(void){bool v;\n");
    let mut wasm = String::from(
        r#"const assert=require("node:assert/strict");
const k=new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("test.wasm"))).exports;
const p=k.memory.grow(1)*65536;
const u=new Uint8Array(k.memory.buffer,p);
function check(a,b,x,y,status,value) {
  new Uint32Array(u.buffer,p,4).set([p+16,a.length,p+20,b.length]);
  u.set(Buffer.from(a),16); u.set(Buffer.from(b),20); u[24]=2;
  assert.equal(k.laser_matches(p,p+8,x,y,p+24),status);
  if(!status) assert.equal(u[24],+value);
}
"#,
    );
    let words = ["", "A", "B", "AA", "AB", "BA", "BB"];
    for a in words {
        for b in words {
            for (x, y) in [(0, 0), (0, 1), (1, 1), (2, 1), (u32::MAX, 0), (u32::MAX, 1)] {
                let bytes = |s: &str| Val::Bytes(s.as_bytes().to_vec());
                let got = pilot.eval_fn(
                    "matches",
                    &mut [bytes(a), bytes(b), Val::Int(x.into()), Val::Int(y.into())],
                );
                let want = answer(a.as_bytes(), b.as_bytes(), x, y);
                match want {
                    Ok(v) => {
                        assert_eq!(got, ExecOutcome::Return(Val::Bool(v)));
                        writeln!(src,"  if matches(a:b\"{a}\",b:b\"{b}\",start:{x},delta:{y})!={v}: return false").unwrap();
                    }
                    Err(1) => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Bounds { .. }))),
                    Err(2) => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Overflow { .. }))),
                    _ => unreachable!(),
                }
                let status = want.err().unwrap_or(0);
                let v = want.unwrap_or(false);
                writeln!(wasm, "check('{a}','{b}',{x},{y},{status},{v});").unwrap();
                let desc =
                    |s: &str| format!("(LaserSliceU8){{(const uint8_t*)\"{s}\",{}}}", s.len());
                writeln!(
                    native,
                    "assert(laser_matches({},{},{x}u,{y}u,&v)=={status});",
                    desc(a),
                    desc(b)
                )
                .unwrap();
                if status == 0 {
                    writeln!(native, "assert(v=={v});").unwrap();
                }
            }
        }
    }
    src.push_str("  return true\n");
    t.build(&src, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    native.push_str("}\n");
    t.write("answers.c", &native);
    t.run("cc", &["answers.c", "libdecision.a", "-o", "answers"], true);
    t.run("./answers", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--target=wasm32",
            "--release",
            "--lean",
            "-o",
            "test.wasm",
        ],
        true,
    );
    t.write("run.cjs", &wasm);
    t.run("node", &["run.cjs"], true);
}

#[test]
fn read_before_mutation_then_observe_the_edit() {
    let t = Trial::new("edit-answers");
    let mut src = String::from(
        "fn first(n:u32,ok:bool) -> u32:\n  if ok: return n\n  return 9999\n\npub fn test_edit() -> bool:\n  var a:Arena[u8]=arena_new(0)\n",
    );
    let mut expected = Vec::new();
    for b in [12u8, 0, 255, 37] {
        let len = expected.len();
        expected.push(b);
        expected[len] ^= 1;
        writeln!(src,"  if first(a.len,a.push({b}))!={len}: return false\n  if true:\n    let w=a.as_mut_slice()\n    w[{len}]=w[{len}]^1").unwrap();
    }
    for (i, v) in expected.into_iter().enumerate() {
        writeln!(src, "  if a.at({i})!={v}: return false").unwrap();
    }
    src.push_str("  return true\n");
    t.write("state.lsrk", &src);
    t.run(LASER, &["test", "state.lsrk", "--json"], true);
    t.write("state.lsrk", &src.replacen("a.len,", "a.len+1,", 1));
    assert!(
        t.run(LASER, &["test", "state.lsrk", "--json"], false)
            .contains("\"failed\":1")
    );
}

#[test]
fn unit_has_no_value_even_in_dead_or_shadowed_reads() {
    let t = Trial::new("unit");
    let pre = "fn done() -> unit:\n  return\nfn read(x:bool) -> bool:\n  return x\npub fn test_answer() -> bool:\n";
    for body in [
        "  return done()",
        "  if done(): return true\n  return false",
        "  return true or done()",
        "  return read(done())",
        "  var x=done()\n  return true",
        "  let x:bool=done()\n  return true",
        "  let x=done()\n  return x",
        "  let x=true\n  if false:\n    let x=done()\n    return x\n  return x",
        "  let x=done()\n  while false:\n    invariant x\n    break\n  return true",
    ] {
        t.write("unit.lsrk", &format!("{pre}{body}\n"));
        let log = t.run(LASER, &["check", "unit.lsrk"], false);
        assert!(log.contains("unit call produces no value"), "{body} {log}");
    }
    let ok = format!("{pre}  let x=true\n  if true:\n    let x=done()\n  return x\n");
    t.write("unit.lsrk", &ok);
    t.run(LASER, &["test", "unit.lsrk", "--json"], true);
    let beam = laser_syntax::compact::lower(&ok).unwrap();
    let m = laser_ir::elaborate_k("unit", &beam, &[], None).0;
    assert_eq!(
        m.functions[2]
            .locals
            .iter()
            .filter(|l| l.name == "x")
            .count(),
        1
    );
}

#[test]
fn imported_return_type_is_rechecked_on_a_warm_build() {
    let t = Trial::new("unit-import");
    let src = "from \"provider.lsrk\" import done\n@export_abi\npub fn ok() -> bool:\n  let v=done()\n  return v\n";
    for valid in [true, false, true] {
        t.write(
            "provider.lsrk",
            if valid {
                "pub fn done() -> bool:\n  return true\n"
            } else {
                "pub fn done() -> unit:\n  return\n"
            },
        );
        let log = t.build(src, valid);
        if !valid {
            assert!(log.contains("unit call produces no value"), "{log}");
            t.build(&src.replace("return v", "return true"), true);
        }
    }
}

#[test]
fn only_an_entire_unit_call_can_be_a_statement() {
    let t = Trial::new("call-statement");
    let src = "fn mark(edit s:Slice[u8]) -> unit:
  if s.len>0: s[0]+=1
  return
pub fn test_mark() -> bool:
  var a:FixedArray[u8,4]=fixed_new()
  mark(edit s:a.as_mut_slice())
  if true: mark(edit s:a.as_mut_slice())
  if false: mark(edit s:a.as_mut_slice())
  return a[0]==2
";
    t.write("mark.lsrk", src);
    t.run(LASER, &["test", "mark.lsrk", "--json"], true);
    for statement in [
        "mark()",
        "unknown()",
        "mark(edit s:a.as_mut_slice())+mark(edit s:a.as_mut_slice())",
        "mark(edit s:a.as_mut_slice())(1)",
    ] {
        t.write(
            "mark.lsrk",
            &src.replacen("mark(edit s:a.as_mut_slice())", statement, 1),
        );
        t.run(LASER, &["check", "mark.lsrk"], false);
    }
    let status = src
        .replace("-> unit", "-> bool")
        .replace("  return\n", "  return true\n");
    t.write("mark.lsrk", &status);
    let log = t.run(LASER, &["check", "mark.lsrk"], false);
    assert!(log.contains("a call statement must return unit"), "{log}");
    let client = "from \"provider.lsrk\" import done\n@export_abi\npub fn ok() -> bool:\n  done()\n  return true\n";
    for valid in [true, false, true] {
        t.write(
            "provider.lsrk",
            if valid {
                "pub fn done() -> unit:\n  return\n"
            } else {
                "pub fn done() -> bool:\n  return false\n"
            },
        );
        let log = t.build(client, valid);
        if !valid {
            assert!(log.contains("a call statement must return unit"), "{log}");
        }
    }
}
