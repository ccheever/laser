"""Constrain just the arena that holds the resize Scene."""
import sys
from pathlib import Path
body = Path(sys.argv[1]).read_text().split("owner GcViewsScene:",1)[1]
print("owner GcViewsShortScene:" + body.replace("Arena[GcResizeView]=arena_new(0)",
                                               "Arena[GcResizeView]=arena_new(1)"))
print("""
pub fn test_gc_views_scene_exhaustion() -> bool:
	facets no_gc
	var view: GcViewsShortScene=GcViewsShortScene()
	var r: FixedArray[u32, 4]=fixed_new()
	r[1]=123
	if view.resize(anchor: true, edge: f32_to_bits(3.0), top: f32_to_bits(4.0), edit result: r.as_mut_slice())!=4: return false
	return r[1]==123
""")
