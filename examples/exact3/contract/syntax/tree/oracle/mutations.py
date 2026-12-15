"""Run each fault against actual replay functions, trimming unrelated K code."""
from pathlib import Path
import os, re, subprocess
source = Path("checks.lsrk").read_text()
def select(code, tests):
    units = re.split(r"(?=^(?:(?:pub )?fn|record|sum|const) )",code,flags=re.M)
    names = {m[1]: u.replace('@export_abi','') for u in units
             if (m:=re.match(r"(?:pub )?(?:fn|record|sum|const) (\w+)",u))}
    pending = [n for n in names if re.match("test_cs_tree_"+tests,n)]
    keep = set()
    while pending:
        n = pending.pop()
        if n in keep: continue
        keep.add(n)
        pending.extend(set(re.findall(r"\b\w+\b",names[n])) & names.keys() - keep)
    return "".join(unit for key,unit in names.items() if key in keep)
seeds = [
    ("store", "d.rows=id+1","d.rows=id","store"),
    ("control","case_eq(a: word, b: b\"checkbox","case_eq(a: word, b: b\"CheckX","vector_"),
    ("arms","tag==18","tag==19","vector_"),
    ("text","scratch[a]&scratch[b]","scratch[a]|scratch[b]","vector_"),
    ("part", "dst[pos]=32", "dst[pos]=33", "failed_attribute"),
    ("state", "attr[0]!=58", "attr[0]==58", "vector_"),
    ("spelling", "a.len>64", "a.len>=64", "vector_"),
    ("suggest", "found=i", "found=0", "vector_"),
]
if __name__=="__main__":
    with open('rejected','w') as log:
        for name, old, new, tests in seeds:
            variant=select(source,tests)
            assert variant.count(old)==1,old
            f=Path(f"seed_{name}.lsrk")
            f.write_text(variant.replace(old,new))
            p=subprocess.run([os.environ['LASER'],'test',str(f)],text=True,capture_output=True)
            out=p.stdout+p.stderr
            f.with_suffix('.log').write_text(out)
            assert p.returncode and re.search("FAIL test_cs_tree_"+tests,out), (name,out[:700])
            print(name, file=log)
            print("rejected", name)
