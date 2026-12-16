use super::bytes;
use std::time::Duration;

pub fn emit() {
    for (i, (s, n)) in [(0,0), (0,1), (1,0), (4,294_967_295), (4,294_967_296),
        (u32::MAX as u64,9), (1u64<<32, 0), (u64::MAX,999_999_999)].into_iter().enumerate() {
        let stamp = format!("{:032x}", Duration::new(s,n).as_nanos());
        let aside = format!(".exposed~.{s}");
        println!("pub fn test_sec_stamp_{i}() -> bool:\n\tfacets no_gc, fuel
	var dst: FixedArray[u8,32]=fixed_new()
	if sec_stamp(seconds: {s},nanos: {n},edit dst: dst.as_mut_slice())!=32: return false
	if not gr_eq(a: dst.as_slice(),b: {}): return false
	if sec_aside(name: b\".exposed~\",suffix: {s},edit dst: dst.as_mut_slice())!={}: return false
	return gr_eq(a: dst.as_slice().take({}),b: {})",bytes(stamp),aside.len(),aside.len(),bytes(aside));
    }
    let binding: &[u8] = b"2 1 2 3 4\n";
    for (i, x) in [b"".as_slice(), b"2 1 2 3 4",binding,b"2 1 2 3 4\n/",b"2 1 2 3 4\n+",
        b"2 1 2 3 4\n/x",b"2 1 2 3 5\n/",b".",b"..",b".lease~",b".stage~",b"\xff"].into_iter().enumerate() {
        let prefix = x.strip_prefix(binding)==Some(b"/");
        let exact = x==binding;
        let populated = !matches!(x,b"."|b".."|b".lease~"|b".stage~");
        let b=bytes(binding);
        let x=bytes(x);
        println!("pub fn test_sec_marker_{i}() -> bool:\n\tfacets no_gc, fuel
	if sec_marker(observed: {x},binding: {b},prefix: true)!={prefix}: return false
	if sec_marker(observed: {x},binding: {b},prefix: false)!={exact}: return false
	return sec_populated(child: {x},marker: b\".lease~\",stage: b\".stage~\")=={populated}");
    }
}
