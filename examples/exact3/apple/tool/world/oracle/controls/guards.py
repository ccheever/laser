"""Exercise the two surviving manifest guards in a scratch K program."""
from pathlib import Path
import sys
import os

sys.path.insert(0, str(Path("oracle").resolve()))
from replay import focused, test

CASES = r'''
pub fn test_at_world_contacts_allocation() -> bool:
	facets fuel
	var e: FixedArray[u32,128]=fixed_new()
	var t: FixedArray[u8,128]=fixed_new()
	var d: FixedArray[u8,128]=fixed_new()
	let keys=b"\x01\x00\x00\x00a"
	let empty=at_world_contacts(s: b"{\"apple\":{\"twoFingerWorlds\":[]}}",keys:,edit e: e.as_mut_slice(),edit t: t.as_mut_slice(),edit d: d.as_mut_slice())
	let full=at_world_contacts(s: b"{\"apple\":{\"twoFingerWorlds\":[\"a\"]}}",keys:,edit e: e.as_mut_slice(),edit t: t.as_mut_slice(),edit d: d.as_mut_slice())
	return empty==0 and full== -4294967296

pub fn test_at_world_artifact_cursor() -> bool:
	facets fuel
	var e: FixedArray[u32,32]=fixed_new()
	var t: FixedArray[u8,8]=fixed_new()
	var d: FixedArray[u8,64]=fixed_new()
	let a=at_world_artifact(s: b"{}\n",edit e: e.as_mut_slice(),edit t: t.as_mut_slice(),edit d: d.as_mut_slice())
	let b=at_world_artifact(s: b"{}",edit e: e.as_mut_slice(),edit t: t.as_mut_slice(),edit d: d.as_mut_slice())
	return a>AT_WORLD_ERROR and a==b and d.as_slice().eq_at(0,b"Cargo did not report the world archive")
'''

def check():
    src = focused("manifest", [])
    # Set the actual Arena budget below one row. Preserve the push and
    # its return code. Only the contacts function gets the smaller budget.
    start = src.index("fn at_world_surfaces(")
    allocation = "var rows: Arena[AtWorldName]=arena_new(0)"
    assert allocation in src[start:]
    src = src[:start] + src[start:].replace(allocation, allocation.replace("(0)", "(1)"), 1)
    # Observe the internal bound before the next loop guard can hide an
    # overshoot. At u32::MAX, that same increment would overflow.
    cursor = "if p<s.len: p+=1\n\t\tlet status=at_world_json(s: line"
    assert src.count(cursor) == 1
    src = src.replace(cursor, cursor.replace("let status=", "if p>s.len: return -4294967296\n\t\tlet status=")) + CASES
    test(src)
    faults = [("if r==2: return -4294967296", "if false: return -4294967296", "contacts_allocation"),
              ("if p<s.len: p+=1\n\t\tif p>s.len", "if p<=s.len: p+=1\n\t\tif p>s.len", "artifact_cursor")]
    for before, after, name in faults:
        assert src.count(before) == 1
        if not test(src.replace(before, after), True):
            raise ValueError("surviving guard " + name)
        log = (Path(os.environ["TMPDIR"])/"results.log").read_text()
        if "FAIL test_at_world_" + name not in log:
            raise ValueError("unrelated refusal " + name)
    return [name for _, _, name in faults]

if __name__ == "__main__":
    print(check())
