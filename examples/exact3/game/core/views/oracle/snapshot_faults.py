"""Inject provider failures into isolated copies, keeping all owner checks."""
from pathlib import Path
import sys

body = Path(sys.argv[1]).read_text().split("owner GcViewsSnapshot:", 1)[1]
for operation in ("boxes", "values", "trace", "claim"):
    name = "GcViewsFault" + operation.capitalize()
    text = body
    if operation == "claim":
        # A bad provider return with just one mismatched field must be
        # detected independently. No change to the arena or actual claims.
        start = "\t\tlet row=gc_buffer_find(edit rows: values, token: proof.token)"
        text = text.replace(start, start.replace("let row", "var row") + """
		if word==1: row.claims=1
		else: row.look=0""")
    else:
        header = next(s for s in body.splitlines() if s.startswith("\t"+operation+": Arena["))
        text = text.replace(header, header.replace("arena_new(0)", "arena_new(1)"))
    assert text != body
    print("owner " + name + ":" + text)
    print(f"""
pub fn test_gc_views_snapshot_fault_{operation}() -> bool:
	facets no_gc, fuel
	var proof: {name}={name}()
	var r: FixedArray[u64, 2]=fixed_new()""")
    if operation == "claim":
        print("""
	if proof.acquire(look: 3, word: 1, behavior: 0, edit projected: r.as_mut_slice())!=3: return false
	if proof.acquire(look: 3, word: 2, behavior: 0, edit projected: r.as_mut_slice())!=3: return false
	return proof.outstanding()==4 and proof.retire()==1 and proof.outstanding()==0""")
    elif operation == "trace":
        print("""
	if proof.acquire(look: 3, word: 4, behavior: 3, edit projected: r.as_mut_slice())!=1: return false
	if proof.retire()!=4 or proof.outstanding()!=2: return false
	return proof.retire()==4 and proof.outstanding()==2""")
    else:
        print("""
	if proof.acquire(look: 3, word: 4, behavior: 0, edit projected: r.as_mut_slice())!=4: return false
	if proof.acquire(look: 3, word: 4, behavior: 0, edit projected: r.as_mut_slice())!=3: return false
	return proof.outstanding()==0 and proof.retire()==1""")
