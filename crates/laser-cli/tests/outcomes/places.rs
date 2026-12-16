//! @ref LLP 0043.030.000#revision
//! @ref LLP 0043.030.001#revision
use super::{LASER, Trial};

const COUNTS: &str = "record Pair:
  n:u32
  peer:u32
record Counts:
  pair:Pair
  total:u32
";

const OPS: &str = "pub fn bump(edit n:u32) -> u32:
  n+=1
  return n
pub fn mark(edit n:u32, by:u32) -> bool:
  n=n+by
  return false
pub fn clear(edit n:u32) -> unit:
  n=0
  return
";

const APP: &str = "fn sum(x:u32,y:u32) -> u32:
  return x+y
fn two(edit a:u32, edit b:u32) -> unit:
  a+=2
  b+=3
  return
fn reset(edit p:Pair) -> unit:
  p=Pair(n:2,peer:8)
  return
pub fn test_edits() -> bool:
  var c=Counts(pair:Pair(n:4,peer:9),total:6)
  var z=c
  if sum(x:z.pair.n,y:bump(edit n:z.pair.n))!=9 or z.pair.n!=5: return false
  if sum(x:bump(edit n:z.pair.n),y:z.pair.n)!=12: return false
  let before=c.pair.n+bump(edit n:c.pair.n)
  if before!=9 or c.pair.n!=5 or c.pair.peer!=9: return false
  let after=bump(edit n:c.pair.n)+c.pair.n
  if after!=12: return false
  c.total=bump(edit n:c.total)+1
  if c.total!=8: return false
  if mark(edit n:c.total,by:3) or c.total!=11: return false
  var d=c
  two(edit a:c.total,edit b:d.total)
  if c.total!=13 or d.total!=14: return false
  clear(edit n:c.total)
  reset(edit p:d.pair)
  return c.total==0 and d.pair.peer==8 and d.pair.n==2 and c.pair.n==6
";

#[test]
fn return_before_the_next_read_and_commit_even_on_false() {
    let t = Trial::new("commit");
    t.write("ops.lsrk", OPS);
    for header in [OPS, "from \"ops.lsrk\" import bump, mark, clear\n"] {
        let src = format!("{header}{COUNTS}{APP}");
        t.write("app.lsrk", &src);
        t.run(LASER, &["test", "app.lsrk", "--json"], true);
        t.run(
            LASER,
            &[
                "build",
                "app.lsrk",
                "--release",
                "--lean",
                "--static-lib",
                "./libapp.a",
            ],
            true,
        );
        for conflict in [
            "mark(edit n:c.total,by:c.pair.peer)",
            "mark(edit n:c.total,by:bump(edit n:c.pair.n))",
            "mark(edit n:c.total,by:c.total+1)",
            "mark(edit n:c.total,by:(c.pair.n))",
        ] {
            t.write(
                "app.lsrk",
                &src.replace("mark(edit n:c.total,by:3)", conflict),
            );
            let err = t.run(LASER, &["check", "app.lsrk"], false);
            assert!(err.contains("LSR1003"), "{err}");
        }
        for (from, to) in [
            ("var c=", "let c="),
            ("edit b:d.total", "edit b:c.pair.n"),
            ("edit p:d.pair", "edit p:d.total"),
            ("edit p:d.pair", "edit p:Pair(n:0,peer:3)"),
            ("clear(edit n:c.total)", "clear(edit n:c.pair)"),
            (
                "clear(edit n:c.total)",
                "clear(edit n:Counts(pair:d.pair,total:2).total)",
            ),
            ("clear(edit n:c.total)", "clear(n:c.total)"),
            ("clear(edit n:c.total)", "clear(edit k:c.total)"),
        ] {
            t.write("app.lsrk", &src.replace(from, to));
            t.run(LASER, &["check", "app.lsrk"], false);
        }
        t.write("app.lsrk", &src);
        t.run(LASER, &["test", "app.lsrk", "--json"], true);
    }
}

#[test]
fn overlapping_uses_in_outer_arguments_and_old_proofs() {
    let t = Trial::new("overlap");
    // The grid computes a replacement from a completed helper call.
    let src = format!(
        "{COUNTS}{OPS}fn narrow(x:u32) -> u32:
  return x
fn set(edit c:Counts, value:u32) -> unit:
  c.total=value
  return
pub fn test_replace() -> bool:
  var c=Counts(pair:Pair(n:1,peer:2),total:4)
  set(edit c:,value:narrow(c.total+1))
  return c.total==5
"
    );
    t.write("app.lsrk", &src);
    t.run(LASER, &["test", "app.lsrk"], true);
    t.write(
        "app.lsrk",
        &src.replace("narrow(c.total+1)", "narrow(bump(edit n:c.total))"),
    );
    let err = t.run(LASER, &["check", "app.lsrk"], false);
    assert!(err.contains("LSR1003"), "{err}");
    // The plan tables port computes a capacity argument from t.rows.
    t.write(
        "app.lsrk",
        &src.replace("narrow(c.total+1)", "c.total*4")
            .replace("return c.total==5", "return c.total==16"),
    );
    t.run(LASER, &["test", "app.lsrk"], true);
    for expr in ["c.total", "c.pair.n", "(c.total)"] {
        t.write(
            "app.lsrk",
            &format!(
                "{COUNTS}{OPS}fn f(x:u32,y:u32,edit c:Counts) -> u32:
  c.total=x
  return y
pub fn bad(edit c:Counts, edit n:u32) -> u32:
  return f(x:{expr},y:bump(edit n:),edit c:)
"
            ),
        );
        let err = t.run(LASER, &["check", "app.lsrk"], false);
        assert!(err.contains("LSR1003"), "{err}");
    }
    t.write(
        "app.lsrk",
        &format!(
            "{COUNTS}{OPS}fn f(edit a:Counts,x:u32,y:u32) -> u32:
  a.total=x
  return y
pub fn conflict(edit a:Counts,edit n:u32) -> u32:
  return f(edit a:,x:a.total,y:bump(edit n:))
"
        ),
    );
    let err = t.run(LASER, &["check", "app.lsrk"], false);
    assert!(err.contains("LSR1003"), "{err}");
    for args in ["edit c:,x:bump(edit n:c.total)", "edit c:,x:c.total"] {
        for reverse in [false, true] {
            let (params, values) = if reverse {
                let (a, b) = args.split_once(',').unwrap();
                ("x:u32,edit c:Counts", format!("{b},{a}"))
            } else {
                ("edit c:Counts,x:u32", args.to_owned())
            };
            t.write("app.lsrk",&format!("{COUNTS}{OPS}fn apply({params}) -> u32:\n  return x\npub fn bad(edit c:Counts) -> u32:\n  return apply({values})\n"));
            let err = t.run(LASER, &["check", "app.lsrk"], false);
            assert!(err.contains("LSR1003"), "{err}");
        }
    }
    let src = format!(
        "{COUNTS}fn change(edit n:u32, v:u32) -> unit:
  n=v
  return
pub fn read(edit c:Counts,s:Slice[u8]) -> u8:
  facets no_gc
  certify no_trap
  if c.total>=s.len: return 0
  change(edit n:c.total,v:s.len)
  return s[c.total]
"
    );
    t.write("app.lsrk", &src);
    t.run(LASER, &["verify", "app.lsrk", "--lean"], false);
    t.write(
        "app.lsrk",
        &src.replace("  change(edit n:c.total,v:s.len)\n", ""),
    );
    t.run(LASER, &["verify", "app.lsrk", "--lean"], true);
}

const INDEX: &str = "record Cell:
  key:u32
  data:Pair
record Cursor:
  slot:u32
@export_abi
pub fn put(edit rows:Slice[Cell],i:u32,j:u32) -> unit:
  let c=Cursor(slot:i)
  rows[c.slot].key=c.slot+1
  rows[j+0].data.n=rows[i].key+1
  return
pub fn test_items() -> bool:
  var rows:FixedArray[Cell,2]=fixed_new()
  rows[0].data.peer=9
  put(edit rows:rows.as_mut_slice(),i:0,j:0)
  if rows[0].key!=1 or rows[0].data.n!=2 or rows[0].data.peer!=9: return false
  put(edit rows:rows.as_mut_slice(),i:0,j:1)
  return rows[0].key==1 and rows[1].key==0 and rows[1].data.n==2
";

#[test]
fn row_updates_preserve_peers_and_reject_calls() {
    let t = Trial::new("items");
    t.write(
        "name.lsrk",
        &format!(
            "{COUNTS}pub fn set(edit rows:Slice[Pair],edit:u32) -> unit:
  rows[0].n=edit
  return
"
        ),
    );
    t.run(LASER, &["check", "name.lsrk"], true);
    let src = format!("{COUNTS}{OPS}{INDEX}");
    t.write("items.lsrk", &src);
    t.run(LASER, &["test", "items.lsrk", "--json"], true);
    for (from, to) in [
        (
            "rows[c.slot].key=c.slot+1",
            "var n=i\n  rows[c.slot].key=(bump(edit n:))",
        ),
        (
            "rows[c.slot].key=c.slot+1",
            "var n=i\n  rows[bump(edit n:)].key=n",
        ),
        (
            "rows[c.slot].key=c.slot+1",
            "let byte:u8=0\n  rows[byte].key=1",
        ),
        (
            "rows[c.slot].key=c.slot+1",
            "rows[c.slot].data=Pair(n:1,peer:1)",
        ),
        ("rows[c.slot].key=c.slot+1", "clear(edit n:rows[i].key)"),
        ("rows[c.slot].key=c.slot+1", "rows[c.slot].key+=1"),
        ("rows[c.slot].key=c.slot+1", "rows[c.slot].data.other=1"),
        ("edit rows:Slice", "rows:Slice"),
    ] {
        t.write("items.lsrk", &src.replace(from, to));
        t.run(LASER, &["check", "items.lsrk"], false);
    }
}

const TRAPS: &str = "@export_abi
pub fn put(edit rows:Slice[Pair],i:u32,d:u32) -> unit:
  rows[i+1].n=10/d
  return
fn increment(edit n:u32) -> u32:
  n+=1
  return n
@export_abi
pub fn add(edit a:Counts,edit b:Counts) -> u32:
  return a.total+increment(edit n:b.total)
fn attempt(edit n:u32,d:u32) -> bool:
  requires d!=7
  n=41
  n=n/d
  return false
@export_abi
pub fn apply(edit c:Counts,d:u32) -> bool:
  return attempt(edit n:c.pair.n,d:)
@export_abi
pub fn later(edit c:Counts,d:u32) -> bool:
  return attempt(edit n:c.pair.n,d:10/d)
";
const GUARD: &str = "record Flag:
  valid:bool
@export_abi
pub fn guarded(i:u32,d:u32) -> bool:
  var flags:Arena[Flag]=arena_new(2)
  if not flags.push(Flag(valid:false)): return false
  if not flags.push(Flag(valid:false)): return false
  var buf:FixedArray[u32,2]=fixed_new()
  flags[i+1].valid=d!=1 and buf[1/d]==0
  return flags[1].valid
";

#[test]
fn a_trap_skips_writeback_and_the_index_precedes_rhs_guards() {
    use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
    let t = Trial::new("field-traps");
    let portable = format!("{COUNTS}{TRAPS}");
    let src = format!("{portable}{GUARD}");
    let beam = laser_syntax::compact::lower(&src).unwrap();
    let module = laser_ir::elaborate_k("traps", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut pilot = PilotState::new(&module, 10000);
    for (i, d) in [(1, 0), (u32::MAX, 0), (0, 0), (0, 1), (0, 2)] {
        let got = pilot.eval_fn("guarded", &mut [Val::Int(i.into()), Val::Int(d)]);
        match (i, d) {
            (1, _) => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Bounds { .. }))),
            (u32::MAX, _) => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Overflow { .. }))),
            (_, 0) => assert_eq!(got, ExecOutcome::Trap(PilotTrap::DivByZero)),
            _ => assert_eq!(got, ExecOutcome::Return(Val::Bool(d != 1))),
        }
    }
    t.build(&src, true);
    t.write(
        "traps.c",
        r#"#include "decision.h"
#include <assert.h>
int main(void) {
  bool b=true;
  Counts c={{4,9},7};
  assert(laser_apply(&c,7,&b)==LASER_TRAP_CONTRACT && c.pair.n==4);
  assert(laser_later(&c,0,&b)==LASER_TRAP_DIVZERO && c.pair.n==4);
  assert(laser_apply(&c,0,&b)==LASER_TRAP_DIVZERO && c.pair.n==4);
  assert(!laser_apply(&c,2,&b) && !b && c.pair.n==20 && c.pair.peer==9 && c.total==7);
  uint32_t sum=0;
  assert(!laser_add(&c,&c,&sum) && sum==15 && c.total==8);
  assert(laser_guarded(1,0,&b)==LASER_TRAP_BOUNDS);
  assert(laser_guarded(UINT32_MAX,0,&b)==LASER_TRAP_OVERFLOW);
  assert(laser_guarded(0,0,&b)==LASER_TRAP_DIVZERO);
  assert(!laser_guarded(0,1,&b) && !b);
  Pair p[2]={{1,2},{3,4}};
  LaserMutRows_Pair rows={p,2};
  assert(laser_put(rows,1,0)==LASER_TRAP_BOUNDS);
  assert(laser_put(rows,UINT32_MAX,0)==LASER_TRAP_OVERFLOW);
  assert(laser_put(rows,0,0)==LASER_TRAP_DIVZERO && p[1].n==3);
  assert(!laser_put(rows,0,2) && p[1].n==5 && p[1].peer==4);
}"#,
    );
    t.run("cc", &["traps.c", "libdecision.a", "-o", "traps"], true);
    t.run("./traps", &[], true);
    t.write("app.lsrk", &portable);
    let view = t.run(LASER, &["lower-k", "app.lsrk"], true);
    t.write("view.lsr", &view);
    let log = t.run(LASER, &["check", "view.lsr"], false);
    assert!(log.contains("LSR1003"), "{log}");
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            "--target=wasm32",
            "--release",
            "--lean",
            "-o",
            "app.wasm",
        ],
        true,
    );
    t.write("trap.cjs",r#"const assert=require("node:assert/strict")
const k=new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("app.wasm"))).exports
const p=k.memory.grow(1)*65536
const v=new Uint32Array(k.memory.buffer,p,16)
v.set([4,9,7,1,p+32,2,0,0,1,2,3,4])
assert.equal(k.laser_apply(p,7,p+12),4)
assert.equal(k.laser_later(p,0,p+12),3)
assert.equal(k.laser_apply(p,0,p+12),3)
assert.equal(v[0],4)
assert.equal(k.laser_apply(p,2,p+12),0)
assert.deepEqual([...v.slice(0,4)],[20,9,7,0])
assert.equal(k.laser_add(p,p,p+48),0)
assert.equal(v[12],15)
assert.equal(v[2],8)
assert.equal(k.laser_put(p+16,1,0),1)
assert.equal(k.laser_put(p+16,-1,0),2)
assert.equal(k.laser_put(p+16,0,0),3)
assert.equal(v[10],3)
assert.equal(k.laser_put(p+16,0,2),0)
assert.deepEqual([...v.slice(8,12)],[1,2,5,4])"#);
    t.run("node", &["trap.cjs"], true);
    t.write(
        "mixed.lsrk",
        &format!(
            "{}\npub fn test_guard() -> bool:\n  return not guarded(i:0,d:0)\n",
            GUARD.replace("d!=1 and buf[1/d]==0", "(d!=0 and buf[1/d]==0)==true")
        ),
    );
    t.run(LASER, &["test", "mixed.lsrk"], true);
    t.write("guard.lsrk", &GUARD.replace("buf[1/d]==0", "flags.pop()"));
    t.run(LASER, &["check", "guard.lsrk"], false);
}
