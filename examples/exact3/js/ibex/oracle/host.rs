use super::*;
use std::io::Write;
fn lit(b: &[u8]) -> String {
    b.iter().map(|x| format!("\\x{x:02x}")).collect()
}
#[test]
fn host_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_HOST").unwrap()).unwrap();
    digest_cases(&mut f);
    for turn in [true, false] {
        let mut rng = if turn {
            SessionCrypto::call_stream(7)
        } else {
            SessionCrypto::new(Some(7))
        };
        writeln!(
            f,
            "@export_abi
pub fn test_ibx_seed_{turn}() -> bool:
	facets no_gc, fuel
	var state: FixedArray[u32, 33]=fixed_new()
	if not ibx_seed(seed: 7, turn: {turn}, edit state: state.as_mut_slice()): return false"
        )
        .unwrap();
        for n in [8, 16, 65] {
            let mut data = vec![0; n];
            rng.fill(&mut data).unwrap();
            writeln!(
                f,
                "	var dst{n}: FixedArray[u8, {n}]=fixed_new()
	let expected{n}=b\"{}\"
	if not ibx_fill(edit state: state.as_mut_slice(), edit dst: dst{n}.as_mut_slice()): return false
	for i in 0..<{n}:
		if dst{n}[i]!=expected{n}[i]: return false",
                lit(&data)
            )
            .unwrap();
        }
        writeln!(f, "\treturn true").unwrap();
    }
    writeln!(
        f,
        "@export_abi\npub fn test_ibx_console() -> bool:\n\tfacets no_gc, fuel"
    )
    .unwrap();
    for level in ["a", "log", "warn", "error"] {
        for size in [0, 10, 65510, 65511, 65512] {
            let mut s = CallHostState::new(Arc::new(Mutex::new(SessionCrypto::new(None))));
            let left = s.console_left.unwrap();
            s.record_console(level, &"x".repeat(size));
            writeln!(
                f,
                "\tif ibx_console(left: {left}, level: {}, msg: {size})!={}: return false",
                level.len(),
                s.console_left.unwrap_or(usize::MAX)
            )
            .unwrap();
        }
    }
    let mut b = BufferedEntropy::open().unwrap();
    b.offset = 4094;
    b.bytes[4094..].copy_from_slice(&[172, 92]);
    let mut out = [0; 2];
    b.fill(&mut out).unwrap();
    writeln!(f,"	var dst: FixedArray[u8, 2]=fixed_new()
	if ibx_entropy(bytes: b\"\\x00\\xac\\x5c\", offset: 1, edit dst: dst.as_mut_slice())!=2: return false
	return dst[0]=={} and dst[1]=={}",out[0],out[1]).unwrap();
}

fn digest_cases(f: &mut std::fs::File) {
    for (kind,sha) in [(256,Sha::Sha256),(384,Sha::Sha384),(512,Sha::Sha512)] {
        let b=crypto::digest(sha,b"abc");
        writeln!(f,"@export_abi
pub fn test_ibx_hash_{kind}() -> bool:
	facets no_gc, fuel
	let expected=b\"{}\"
	var buf: FixedArray[u8, 64]=fixed_new()
	if ibx_digest(kind: {kind}, data: b\"abc\", edit dst: buf.as_mut_slice())!={}: return false
	for j in 0..<expected.len:
		if buf[j]!=expected[j]: return false
	return true",lit(&b),b.len()).unwrap();
    }
}
