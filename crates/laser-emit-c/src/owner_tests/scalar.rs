use super::*;

// @ref LLP 0035.002#small-results-from-exclusive-owner-calls — a false
// result or a full-width ID must remain distinct from a failed operation.
#[test]
fn scalar_values_and_error_priority_survive_a_partial_write() {
    let source = r#"record Row:
	value: u32

owner Trial:
	rows: Arena[Row]=arena_new(0)
	index: u32=0

	record Ticket:
		code: u32

	fn issue(n: u32) -> Ticket:
		facets no_gc
		return Ticket(code: n)

	fn put(n: u32) -> u32:
		facets no_gc
		index=n
		return index

	fn modify(ticket: Ticket, accept: bool) -> bool:
		facets no_gc
		if not accept: return false
		index=ticket.code
		return true

	fn see() -> u32:
		facets no_gc
		return index

	fn touch(edit words: Slice[u32], divisor: u32) -> bool:
		facets no_gc
		index=42
		words[0]=index
		return index/divisor!=0

	fn other(n: u64) -> u64:
		facets no_gc
		index=as_u32(n)
		return n
"#;
    let (beam, owner) = host_owner(source, "Trial").unwrap();
    let mut m = elaborate_source("trial", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let driver = r#"
use host::{Error::*,Session};
fn main() {
    let mut s=Session::new(2).unwrap();
    assert_eq!(s.put(0,1),Err(Closed));
    assert_eq!(s.put(2,1),Err(Bounds));
    s.create(0).unwrap();
    let t=s.issue(0,32769).unwrap();
    assert_eq!(s.modify(1,&t,true),Err(Closed));
    assert_eq!(s.modify(2,&t,true),Err(Bounds));
    for n in [0,1,1<<31,u32::MAX]{
        assert_eq!(s.put(0,n),Ok(n));
        assert_eq!(s.modify(0,&t,false),Ok(false));
        assert_eq!(s.see(0),Ok(n));
        assert_eq!(s.modify(0,&t,true),Ok(true));
        assert_eq!(s.see(0),Ok(32769));
    }
    assert_eq!(s.other(0,u64::MAX),Ok(u64::MAX));
    let mut words=[0u32;1];
    assert_eq!(s.touch(0,&mut words,0),Err(Trap));
    assert_eq!(words,[42]);
    assert_eq!(s.modify(2,&t,true),Err(Bounds));
    assert_eq!(s.modify(1,&t,true),Err(Trap));
    assert_eq!(s.put(0,1),Err(Trap));
    assert_eq!(s.other(0,1),Err(Trap));
    s.restart();
    assert_eq!(s.modify(2,&t,true),Err(WrongSession));
    assert_eq!(s.modify(0,&t,true),Err(WrongSession));
    s.create(0).unwrap();
    assert_eq!(s.see(0),Ok(0));
    assert_eq!(s.touch(0,&mut words,43),Ok(false));
    assert_eq!(s.touch(0,&mut words,1),Ok(true));
    s.destroy(0).unwrap();
    assert_eq!(s.put(0,1),Err(Closed));
}
"#;
    let regular = emit_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(regular, "scalar-state", driver);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    run_binding(paged, "paged-scalar-state", driver);
}
