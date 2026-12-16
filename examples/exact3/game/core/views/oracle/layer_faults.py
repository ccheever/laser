"""Expose the pool size in tests, then constrain the retained order arena."""
from pathlib import Path
import sys

body = Path(sys.argv[1]).read_text().split("owner GcViewsLayer:", 1)[1]
field = "order: Arena[u32]=arena_new(0)"
assert body.count(field)==1
print("""
	fn resident() -> u32:
		return used
""")
print("owner GcViewsTight:" + body.replace(field, field.replace("(0)", "(1)")))
print("""
pub fn test_gc_views_order_exhaustion() -> bool:
	facets no_gc, fuel
	var layer: GcViewsTight=GcViewsTight()
	var result: FixedArray[u64, 2]=fixed_new()
	var removed: FixedArray[u32, 2]=fixed_new()
	var report: FixedArray[u64, 4]=fixed_new()
	for i in 0..<2:
		if layer.put(birth: as_u64(i)+1, look: 3, serial: 1, value: 7, kind: 0, behavior: 0, equal: false, edit result: result.as_mut_slice())!=5: return false
	return not layer.finish(serial: 1, edit removed: removed.as_mut_slice(), edit report: report.as_mut_slice())
""")
