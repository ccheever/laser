"""Fail before compilation on constructs that have silently changed results."""
import collections, re

def audit(source):
    code = re.sub(r'b"(?:\\.|[^"\\])*"|//[^\n]*',lambda m:'b""' if m[0][0]=='b' else '',source)
    names=collections.Counter(re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",code,re.M))
    assert not [k for k,v in names.items() if v>1], [k for k,v in names.items() if v>1]
    assert not re.search(r"\b(?:arena_new\s*\(|Slice\s*\[\s*i64\s*\])",code)
    needles=[line for line in code.splitlines() if ".eq_at(" in line]
    assert all(re.search(r'\.eq_at\([^,]+,\s*b""\)',line) for line in needles),needles
    widths=dict(u8=1,u16=2,u32=4,u64=8,f32=4,f64=8,i32=4,i64=8)
    sizes=[int(n)*widths[k] for k,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',code) if k in widths]
    return dict(declarations=len(names),literal_needles=len(needles),largest_scalar_array=max(sizes,default=0),wasm_stack=2097152)

def exports(rust,main,second):
    """Check the root's complete public declaration set against the two actual joins."""
    from pathlib import Path
    import csv
    lib=(rust/"src/lib.rs").read_text()
    modules=re.findall(r"^pub mod (\w+);",lib,re.M)
    assert sorted(modules)==sorted(p.stem for p in (rust/"src").glob("*.rs") if p.stem!="lib")
    assert set(modules)<=set(Path("order").read_text().split())
    names=[(mod,item) for mod,body in re.findall(r"^pub use (\w+)::\{([^}]+)\};",lib,re.M)
           for item in re.findall(r"\w+",body)]
    assert len(re.findall(r"^pub ",lib,re.M))==len(modules)+len(set(m for m,_ in names))
    with Path("oracle/exports.tsv").open() as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    assert names==[(r["module"],r["rust_item"]) for r in rows]
    symbols=set(re.findall(r"^(?:pub fn|const) (\w+)",main+"\n"+second,re.M))
    for row in rows:
        assert row["k_entry"] in symbols,row
    return dict(modules=len(modules),reexports=len(rows))
