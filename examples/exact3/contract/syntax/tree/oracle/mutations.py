"""Run each fault against actual replay functions, trimming unrelated K code."""
from pathlib import Path
import os, re, subprocess
source = Path("checks.lsrk").read_text()
def select(code, tests):
    if tests.startswith("@"):
        keep=tests[1:]
        code="".join(line for line in code.splitlines(keepends=True)
                     if not line.startswith("  if not (") or keep in line or "return false" not in line)
        tests="vector_"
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
    ("forms","tag==2 and paths!=0","tag==2 and paths==0","@cs_tree_test_forms"),
    ("word","partition account keep-sealed","partition account kept-sealed","@cs_tree_test_word"),
    ("outcome","CS_TREE_OUTCOMES, word: name","CS_TREE_OUTCOMES, word: CS_TREE_OUTCOMES","@cs_outcome_variant_from_name"),
    ("refine","if tag<3: return pos","if tag<4: return pos","@cs_tree_test_target"),
    ("pattern","tag==0: return bindings","tag==1: return bindings","@cs_match_pattern_bindings"),
    ("vnext","if cmp==0: a+=1","if cmp!=0: a+=1","@cs_tree_test_merge"),
    ("first_app","if field==9:","if field==99:","@cs_tree_test_merge"),
    ("collections","id: c, field: 2","id: c, field: 1","meta"),
    ("metadata","id: meta, field: 10","id: meta, field: 8","meta"),
    ("prop","mid-start==a.len","mid-start!=a.len","keys"),
    ("store", "d.rows=id+1","d.rows=id","store"),
    ("control","case_eq(a: word, b: b\"checkbox","case_eq(a: word, b: b\"CheckX","@cs_tree_test_controls"),
    ("arms","tag==18","tag==19","@cs_tree_test_type"),
    ("text","scratch[a]&scratch[b]","scratch[a]|scratch[b]","@cs_tree_test_type"),
    ("part", "dst[pos]=32", "dst[pos]=33", "failed_attribute"),
    ("state", "attr[0]!=58", "attr[0]==58", "@cs_state_of"),
    ("spelling", "a.len>64", "a.len>=64", "@cs_one_spelling_edit"),
    ("suggest", "found=i", "found=0", "@cs_tree_test_suggestion"),
]
if __name__=="__main__":
    with open('rejected','w') as log:
        for name, old, new, tests in seeds:
            variant=select(source,tests)
            if tests.startswith("@"):tests="vector_"
            assert variant.split("pub fn test_cs_tree_")[0].count(old)==1,old
            f=Path(f"seed_{name}.lsrk")
            f.write_text(variant.replace(old,new,1))
            p=subprocess.run([os.environ['LASER'],'test',str(f)],text=True,capture_output=True)
            out=p.stdout+p.stderr
            f.with_suffix('.log').write_text(out)
            assert p.returncode and re.search("FAIL test_cs_tree_"+tests,out), (name,out[:700])
            print(name, file=log)
            print("rejected", name)
