"""Constrain each arena independently before accepting the first push."""
from pathlib import Path
import sys

body = Path(sys.argv[1]).read_text().split("owner GcViewsPending:", 1)[1]
for field in ("roots", "links", "pairs", "rows"):
    name = "GcViewsShort" + field.capitalize()
    line = next(s for s in body.splitlines() if s.startswith("\t"+field+": Arena["))
    print("owner " + name + ":" + body.replace(line, line.replace("arena_new(0)", "arena_new(1)")))
    print(f"""
pub fn test_gc_views_pending_short_{field}() -> bool:
	var a: {name}={name}()
	if a.push(index: 0, generation: 2, indexed: true)!=0 or a.count()!=0: return false
	return a.push(index: 0, generation: 2, indexed: false)=={int(field in ("links","pairs"))}
""")

# Two slots fit. A third insertion allocates a complete index page
# before the row reserve fails. Preserve the addresses across a drain.
print("owner GcViewsRetry:" + body.replace("Arena[GcEntity]=arena_new(0)",
                                          "Arena[GcEntity]=arena_new(16)"))
print("""
pub fn test_gc_views_pending_page_after_short_row() -> bool:
	var a: GcViewsRetry=GcViewsRetry()
	var r: FixedArray[u64, 2]=fixed_new()
	if a.push(index: 0, generation: 1, indexed: true)!=1: return false
	if a.push(index: 1, generation: 2, indexed: true)!=1: return false
	if a.push(index: 256, generation: 3, indexed: true)!=0 or a.count()!=2: return false
	if a.transfer(take: true, edit dst: r.as_mut_slice())!=1: return false
	if r[0]!=4294967296 or r[1]!=8589934593: return false
	if a.push(index: 256, generation: 3, indexed: true)!=1: return false
	if a.push(index: 512, generation: 4, indexed: true)!=1: return false
	if a.push(index: 256, generation: 5, indexed: true)!=1 or a.count()!=2: return false
	if a.transfer(take: true, edit dst: r.as_mut_slice())!=1: return false
	return r[0]==21474836736 and r[1]==17179869696
""")
