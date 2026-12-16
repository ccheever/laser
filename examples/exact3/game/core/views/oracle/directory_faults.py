"""A short root must leave the entire directory unavailable."""
from pathlib import Path
import sys

body = Path(sys.argv[1]).read_text().split("owner GcViewsDirectory:", 1)[1]
print("owner GcViewsShortDirectory:" + body.replace("Arena[GcHeldDirectory]=arena_new(0)",
                                                   "Arena[GcHeldDirectory]=arena_new(1)"))
print("""
pub fn test_gc_views_held_short_root() -> bool:
	var a: GcViewsShortDirectory=GcViewsShortDirectory()
	var r: FixedArray[u64, 2]=fixed_new()
	if a.put(row: 1, token: 2, spelling: b"a", word: 29)!=0: return false
	return a.read(row: 1, token: 2, spelling: b"a", declared: true, debug: true, edit result: r.as_mut_slice())==2
""")
