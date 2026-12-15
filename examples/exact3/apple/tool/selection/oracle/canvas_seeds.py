"""Check the five Canvas changes separately from the full automatic sweep."""
import json
from pathlib import Path
import matrix

def check():
    matrix.compile_checker()
    if matrix.once():
        raise RuntimeError("unaltered Canvas failed")
    program=matrix.source()
    results={}
    for name, old, new in [
        ("canvas","if resident: return 2","if resident: return 0"),
        ("canvas","if compile_only: return 0","if compile_only: return 1"),
        ("roster","if phase==4:", "if phase==5:"),
        ("roster_error","expected usize","expected isize"),
        ("drawers","if resident: continue", "if not resident: continue")]:
        original=Path(name+".lsrk").read_text()
        if old not in original or program.count(original)!=1:
            raise RuntimeError(old)
        changed=program.replace(original,original.replace(old,new,1))
        result=matrix.once(changed)
        if result!=1:
            raise RuntimeError((old,result))
        results[old]=result
    return results

if __name__=="__main__":
    print(json.dumps(check(),indent=2))
