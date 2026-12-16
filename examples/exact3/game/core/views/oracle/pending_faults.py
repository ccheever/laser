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
