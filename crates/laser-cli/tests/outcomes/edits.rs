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
