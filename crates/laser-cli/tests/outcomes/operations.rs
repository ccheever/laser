//! @ref LLP 0043.025.007#revised-comparisons — loans, stopping and contract identity.
use super::{LASER, Trial};

const SOURCE: &str = r#"fn each(n:u32, edit log:Slice[u32], hit:fn(i:u32,edit log:Slice[u32])->bool) -> u32:
  facets no_gc, fuel
  for i in 0..<n:
    if hit(i:,edit log:): return i
  return n
fn stop(i:u32,edit log:Slice[u32]) -> bool:
  facets no_gc, fuel
  requires i<3
  log[i]=i+1
  return i==2
fn all_ids(i:u32,edit log:Slice[u32]) -> bool:
  facets no_gc, fuel
  requires i<4
  log[i]=i+10
  return false
pub fn test_visit() -> bool:
  facets no_gc, fuel
  var a:FixedArray[u32,5]=fixed_new()
  a[4]=55
  let first=each(4,edit log:a.as_mut_slice(),hit:stop)
  if first!=2 or a[0]!=1 or a[1]!=2 or a[2]!=3 or a[3]!=0: return false
  let second=each(4,edit log:a.as_mut_slice(),hit:all_ids)
  if second!=4 or a[3]!=13 or a[4]!=55: return false
  let third=each(1,edit log:a.as_mut_slice(),hit:stop)
  return third==1 and a[0]==1 and a[1]==11
fn permit(j:u32) -> bool:
  requires j!=7
  return j>1
fn take(id:u32,pred:fn(u32)->bool,j:u32) -> bool:
  if j==id: return true
  return pred(j)
pub fn test_contact() -> bool:
  return take(7,permit,7) and not take(7,permit,1) and take(7,permit,2)
"#;

#[test]
fn operation_checks_are_charged_to_the_concrete_visit() {
    let t = Trial::new("static-visitors");
    t.write("visitor.lsrk", SOURCE);
    let log = t.run(LASER, &["test", "visitor.lsrk", "--json"], true);
    assert!(log.contains(r#""passed":2"#), "{log}");
    let proof = t.run(LASER, &["verify", "visitor.lsrk", "--lean"], true);
    assert!(!proof.contains("LEAN_RECURSIVE_OR_FORWARD_CALL"), "{proof}");
    t.write(
        "visitor.lsrk",
        &SOURCE.replace("return i==2", "return false"),
    );
    let bad = t.run(LASER, &["test", "visitor.lsrk", "--json"], false);
    assert!(bad.contains("precondition failed on `stop`"), "{bad}");
    assert_eq!(bad.matches("test_visit 4 0").count(), 2, "{bad}");
}
