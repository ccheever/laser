"""Keep the two K joins and the authored test stack within their contracts."""
import csv
import re
from pathlib import Path
from groups import names
import loans

def inspect_sources(paths, replay, work, api, modules):
    # Includes all generated test declarations and ABI bridges.
    joined=work/"audit.lsrk"
    joined.write_text(replay)
    declarations=names([joined,*loans.declarations(work,replay)])
    largest={}
    for path in [*paths,*map(str,modules)]:
        text=re.sub(r"//[^\n]*","",Path(path).read_text())
        # Any introduction of these forms calls for review on both targets.
        for pattern in [r"\.eq_at\(",r"\bf32\b",r"Slice\[i64\]",r"arena_new\("]:
            if pattern==r"arena_new\(" and Path(path) in modules: continue
            assert not re.search(pattern,text), (path,pattern)
        for fn in re.split(r"(?m)^(?:pub )?fn ",text)[1:]:
            arrays=re.findall(r"var \w+: FixedArray\[([ui]\d+),\s*(\d+)\]",fn)
            if arrays:
                size=sum(int(t[1:])//8*int(n) for t,n in arrays)
                largest[str(path),fn.partition('(')[0]]=size
    # Tests run on a 1 MiB stack. The production build uses the default
    # 64 KiB. Leave room for nested calls and the compiler's temporaries.
    for (path,name),size in largest.items():
        assert size <= (65536 if path.startswith('oracle/') else 16384), (name,size)
    paths=[row["rust_path"] for row in csv.DictReader(Path("coverage.csv").open())]
    rows=[row["rust_path"] for f in [api/"coverage.csv",*api.glob("*/coverage.csv")]
          for row in csv.DictReader(f.open())]
    assert len(set(paths))==len(paths)==9 and all(rows.count(p)==1 for p in paths)
    return dict(joined_names=declarations,largest_local_arrays=max(largest.values()),coverage_rows=len(paths))
