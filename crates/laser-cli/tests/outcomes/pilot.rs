//! @ref LLP 0041#pilot-test-costs
use super::{LASER, Trial};

#[test]
fn slice_windows_calls_and_container_arguments_keep_their_values() {
    let t = Trial::new("pilot");
    t.write(
        "other.lsrk",
        r#"pub fn same(x,y:Slice[u8]) -> bool:
  let b=x.tail(1).take(4)
  return b.eq_at(0,y) and b.eq_at(0,b"bcde") and b.read_u32_le(0)==0x65646362
"#,
    );
    t.write(
        "views.lsrk",
        r#"from "other.lsrk" import same
fn read(x:Slice[u32], i:u32) -> u32:
  return x[i]
fn write(edit x:Slice[u32], v:u32) -> u32:
  x[0]=v
  x[x.len-1]=v+1
  return read(x:x,i:0)
fn fill(edit a:Arena[u32], at:u32) -> bool:
  if at!=a.len: return false
  return a.push(at)
fn pair(a,b:Arena[u32], n:u32) -> bool:
  return a.len==n and b.len==n and a.at(n-1)==b.at(n-1)
pub fn test_views() -> bool:
  var a:FixedArray[u32,2048]=fixed_new()
  a[100]=23
  a[105]=17
  for i in 0..<128:
    if read(x:a.as_slice().tail(100).take(5), i:0)!=23: return false
  let r=write(edit x:a.as_mut_slice().tail_mut(101).take_mut(4),v:31)
  if r!=31 or a[100]!=23 or a[101]!=31 or a[104]!=32 or a[105]!=17: return false
  var t:Arena[u32]=arena_new(0)
  for i in 0..<400:
    if not fill(edit a:t,at:t.len): return false
    if not pair(a:t,b:t,n:i+1): return false
  return t.len==400 and t.at(399)==399
pub fn test_bytes() -> bool:
  return same(x:b"abcdef",y:b"bcde")
"#,
    );
    let log = t.run(
        LASER,
        &["test", "--pilot-fuel", "2048", "views.lsrk", "--json"],
        true,
    );
    assert!(
        log.contains("\"passed\":2") && log.contains("\"pilot_fuel\":2048"),
        "{log}"
    );
    let low = t.run(
        LASER,
        &["test", "views.lsrk", "--pilot-fuel=4", "--json"],
        false,
    );
    assert!(
        low.contains("\"passed\":1") && low.contains("\"fuel_exhausted\":1"),
        "{low}"
    );
}

#[test]
fn pilot_allowance_resets_for_every_test_and_rejects_invalid_limits() {
    let t = Trial::new("fuel");
    t.write("steps.lsrk", "fn one() -> bool:\n  return true\npub fn test_first() -> bool:\n  return one()\npub fn test_last() -> bool:\n  return one()\n");
    t.run(LASER, &["test", "steps.lsrk", "--pilot-fuel=1"], true);
    let log = t.run(LASER, &["test", "steps.lsrk", "--json"], true);
    assert!(log.contains("\"pilot_fuel\":5000000"), "{log}");
    for bad in [
        "--pilot-fuel",
        "--pilot-fuel=",
        "--pilot-fuel=0",
        "--pilot-fuel=-1",
        "--pilot-fuel=2.5",
        "--pilot-fuel=18446744073709551616",
    ] {
        assert!(
            t.run(LASER, &["test", "steps.lsrk", bad], false)
                .contains("--pilot-fuel")
        );
    }
    assert!(
        t.run(
            LASER,
            &["test", "steps.lsrk", "--pilot-fuel=4", "--pilot-fuel", "7"],
            false
        )
        .contains("only once")
    );
    assert!(
        t.run(LASER, &["check", "steps.lsrk", "--pilot-fuel=4"], false)
            .contains("laser test")
    );
}
