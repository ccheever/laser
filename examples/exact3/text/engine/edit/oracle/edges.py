"""Check surviving branches on the same small private failure fixtures."""
import re
from sweep import root, snapshot, fragment, scratch
from run import run,laser,test

def edges():
    paths,_=snapshot()
    fixture=(root/"oracle/edges.lsrk").read_text()
    source="\n".join(fragment(p) for p in paths)+"\n"
    base=test(source+fixture,"edge_check")
    # Repeat every matching occurrence where kmutate only reported a line.
    names=[]
    copies=[]
    for name,line,old,new in [
        ("driver",191," or "," and "),("driver",220," or "," and "),
        ("driver",247," or "," and "),("pieces",96,"kind==1 or kind==2","true"),
        ("pieces",97,"kind==4","true"),("placement",19,"false","true"),
        ("profile",81,">=",">"),("profile",92,">=",">"),("profile",92," or "," and "),
        ("storage",6,"<","<=")]:
        rows=(root/(name+".lsrk")).read_text().splitlines()
        first=max(i for i,s in enumerate(rows[:line]) if s.startswith("fn "))
        end=next((i for i in range(line,len(rows)) if rows[i] and not rows[i].startswith("\t")),len(rows))
        fun=rows[first].split("(")[0].split()[1]
        previous=rows[line-1]
        for k,pos in enumerate(m.start() for m in re.finditer(re.escape(old),previous)):
            if name=="driver" and line==247 and k==0:
                # The identical reserve guard checks this pair before writes.
                continue
            rows[line-1]=previous[:pos]+new+previous[pos+len(old):]
            suffix=f"_{name}_{line}_{pos}"
            variant="\n".join(rows[first:end])+"\n"
            trial=fixture.replace("test_te_edit_fault_boundaries","test_te_edit_fault"+suffix)
            # A call inside another function retains its original definition.
            # The fixture calls the mutated helper directly as well.
            if fun=="te_edit_room":
                variant+=source[source.index("fn te_edit_store("):source.index("fn te_edit_snapshot(")]
                variant=variant.replace("te_edit_store","te_edit_store"+suffix)
                trial=trial.replace("te_edit_store","te_edit_store"+suffix)
            copies.append((variant+trial).replace(fun+"(",fun+suffix+"("))
            names.append(suffix)
    import json
    from test_report import checked
    (scratch/"edge_mutants.lsrk").write_text(source+"\n".join(copies))
    report=checked(run,laser,"edge_mutants.lsrk",failure=True)
    count=report["failed"]
    for row in report["entries"][0]["tests"]:
        if row["status"]!="failed": print(row,flush=True)
    assert count==len(names),(count,names)
    return dict(passed_per_arm=base,refused=count,variants=names)

if __name__=="__main__":print(edges())
