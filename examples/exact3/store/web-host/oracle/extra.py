from pathlib import Path
import json
def example():
    body=''.join(Path(f).read_text()+'\n' for f in Path('named.order').read_text().split())
    expected=Path('oracle/named.json').read_bytes()
    literal=json.dumps(expected.decode())
    check=f"""pub fn test_wh_example() -> bool:
	facets fuel
	var dst: FixedArray[u8,40000]=fixed_new()
	let n=wh_named(edit dst: dst.as_mut_slice())
	let expected=b{literal}
	return n==expected.len and dst.as_slice().eq_at(0,expected)
"""
    return body,check

def directives():
    tests="""pub fn test_wh_build() -> bool:
	facets fuel
	var dst: FixedArray[u8,128]=fixed_new()
	if wh_build(target: b"wasm32-unknown-unknownx", edit dst: dst.as_mut_slice())!=0: return false
	if wh_build(target: b"wasm32-unknown-unknowx", edit dst: dst.as_mut_slice())!=0: return false
	if wh_build(target: b"wasm32-unknown-unknown", edit dst: dst.as_mut_slice().take_mut(1))!=4294967295: return false
	let n=wh_build(target: b"wasm32-unknown-unknown", edit dst: dst.as_mut_slice())
	let expected=b"cargo::rustc-link-arg-cdylib=--strip-debug\\ncargo::rustc-link-arg-cdylib=--compress-relocations\\n"
	if n!=expected.len or not dst.as_slice().eq_at(0,expected): return false
	return wh_build(target: b"wasm32-unknown-unknown", edit dst: dst.as_mut_slice().take_mut(expected.len))==n
"""
    return Path('build.lsrk').read_text(),tests
