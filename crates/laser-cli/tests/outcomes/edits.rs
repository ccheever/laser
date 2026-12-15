//! @ref LLP 0041#writeback-for-edit-arguments
use super::{LASER, Trial};

const BUMP: &str = "pub fn bump(edit n:u32) -> u32:
  n+=1
  return n
";
const APP: &str = r#"record Pair:
  left: u32
  right: u32

fn forward(edit n:u32) -> u32:
  return bump(edit n:)

pub fn pass(x:u32) -> u32:
  var pair=Pair(left:x,right:0)
  let old=pair.left
  var item=old
  let seen=forward(edit n:item)
  pair.left=item
  return pair.left

pub fn test_edit() -> bool:
  return pass(4)==5
"#;

#[test]
fn reject_discarded_writes_before_build_even_with_an_unchanged_provider() {
    let t = Trial::new("edits");
    t.write("editors.lsrk", BUMP);
    for header in [BUMP, "from \"editors.lsrk\" import bump\n"] {
        let src = format!("{header}{APP}");
        t.write("app.lsrk", &src);
        t.run(LASER, &["test", "app.lsrk", "--json"], true);
        let build = [
            "build",
            "app.lsrk",
            "--release",
            "--lean",
            "--static-lib",
            "./libapp.a",
        ];
        t.run(LASER, &build, true);
        for expr in ["pair.left", "x", "old", "4", "item+0", "bump(edit n:item)"] {
            let bad = src.replace("forward(edit n:item)", &format!("bump(edit n:{expr})"));
            t.write("app.lsrk", &bad);
            for cmd in [&["check", "app.lsrk"][..], &build[..]] {
                let log = t.run(LASER, cmd, false);
                assert!(
                    log.contains("LSR1003") && log.contains("writable variable"),
                    "{expr} {log}"
                );
            }
        }
        let index = src.replace(
            "let seen=forward(edit n:item)",
            "for i in 0..<3:\n    let seen=bump(edit n:i)",
        );
        t.write("app.lsrk", &index);
        assert!(
            t.run(LASER, &["check", "app.lsrk"], false)
                .contains("LSR1003")
        );
    }
}

#[test]
fn a_writable_borrow_can_be_passed_through_a_let_or_an_expression() {
    let t = Trial::new("borrowed-edits");
    t.write(
        "app.lsrk",
        r#"fn update(edit a:Slice[u32]) -> u32:
  a[0]=8
  return 0
pub fn test_write() -> bool:
  var words:FixedArray[u32,3]=fixed_new()
  if true:
    let v=words.as_mut_slice()
    let ok=update(edit a:v)
  let ok=update(edit a:words.as_mut_slice().tail_mut(1))
  return words[0]==8 and words[1]==8 and words[2]==0
"#,
    );
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
}

// @ref LLP 0043.008#tests — grouping shares the type alone.
#[test]
fn grouped_edit_diagnostics_preserve_mixed_permissions() {
    let t = Trial::new("edit-group");
    let src = "fn set_both(edit a, b:Slice[u8]) -> bool:
  a[0]=1
  b[0]=2
  return true
pub fn test_group() -> bool:
  var x:FixedArray[u8,1]=fixed_new()
  var y:FixedArray[u8,1]=fixed_new()
  let ok=set_both(edit a:x.as_mut_slice(),edit b:y.as_mut_slice())
  return ok and x[0]==1 and y[0]==2
";
    t.write("group.lsrk", src);
    let log = t.run(LASER, &["check", "group.lsrk", "--json"], false);
    for msg in [
        "LSR1003",
        "LSR0107",
        "declare `edit b`",
        "Pass `b` without edit",
    ] {
        assert!(log.contains(msg), "{log}");
    }
    t.write("group.lsrk", &src.replace("edit a, b", "edit a, edit b"));
    t.run(LASER, &["test", "group.lsrk", "--json"], true);
    t.write(
        "group.lsrk",
        &src.replace("  b[0]=2\n", "")
            .replace("edit b:y.as_mut_slice()", "b:y.as_slice()")
            .replace("and y[0]==2", "and y[0]==0"),
    );
    t.run(LASER, &["test", "group.lsrk", "--json"], true);
}

// @ref LLP 0043.003#commit-point — the RHS may replace both leaves
// before the enclosing store. The selected field changes exactly once.
#[test]
fn nested_store_commits_after_the_rhs_and_preserves_siblings() {
    let t = Trial::new("nested-edit");
    let src = "record A:
  x:u32
  y:u32
record B:
  a:A
record C:
  b:B
record D:
  c:C
fn replace(edit d:D,n:u32) -> u32:
  d.c.b.a.x=43
  d.c.b.a.y=d.c.b.a.y+1
  return 20/n
@export_abi
pub fn update(edit d:D,n:u32) -> unit:
  d.c.b.a.x=replace(edit d:,n:)
  return
@export_abi
pub fn test_path() -> bool:
  var d=D(c:C(b:B(a:A(x:1,y:2))))
  d.c.b.a.y=4
  update(edit d:,n:2)
  return d.c.b.a.x==10 and d.c.b.a.y==5
";
    t.build(src, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    t.write(
        "path.c",
        r#"#include "decision.h"
#include <assert.h>
int main(void) {
    D d={0};
    assert(laser_update(&d,0)==LASER_TRAP_DIVZERO);
    assert(d.c.b.a.x==43 && d.c.b.a.y==1);
    assert(!laser_update(&d,2));
    assert(d.c.b.a.x==10 && d.c.b.a.y==2);
}
"#,
    );
    t.run("cc", &["path.c", "libdecision.a", "-o", "path"], true);
    t.run("./path", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--target=wasm32",
            "--release",
            "--lean",
            "-o",
            "path.wasm",
        ],
        true,
    );
    t.write("run.cjs",r#"const assert=require("node:assert/strict");
const k=new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("path.wasm"))).exports;
const p=k.memory.grow(1)*65536;
assert.equal(k.laser_test_path(p),0);
assert.equal(new Uint8Array(k.memory.buffer)[p],1);"#);
    t.run("node", &["run.cjs"], true);
    for replacement in [
        "d.c.b.a.z=4",
        "d.c.b.a.y+=4",
        "d.c.b.a.y=true",
        "d.c.b.a[1]=4",
        "d.b.a=4",
    ] {
        t.write("decision.lsrk", &src.replace("d.c.b.a.y=4", replacement));
        t.run(LASER, &["check", "decision.lsrk"], false);
    }
    t.write("decision.lsrk", &src.replace("var d=", "let d="));
    t.run(LASER, &["check", "decision.lsrk"], false);
    let stale = format!(
        "{src}\npub fn read(edit d:D,s:Slice[u8]) -> u8:\n  facets no_gc\n  certify no_trap\n  if d.c.b.a.y>=s.len: return 0\n  d.c.b.a.y=s.len\n  return s[d.c.b.a.y]\n"
    );
    t.write("decision.lsrk", &stale);
    t.run(LASER, &["verify", "decision.lsrk", "--lean"], false);
}
