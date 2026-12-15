"""Check the boundary cases missed in the first seed-1 sweep."""
from pathlib import Path
import json
import re

# Keep positions as well as expressions to distinguish identical guards.
FAULTS={
    "type_rows":[
        (51,"end-pos<4","end-pos<=4"),
        (81,"pending>end-pos","pending>=end-pos"),
        (81,"count>end-pos","count>=end-pos"),
        (83,"pending>end-pos or names>(end-pos-pending)/4","false"),
    ],
    "surface_arguments":[
        (13,"w.len>=2","w.len>2"),
        (37,"not ct_surface_valid(w) or key.len!=5","false"),
        (46,"enabled!=1 or","enabled!=1 and"),
        (46,"not ct_surface_valid(w) or","not ct_surface_valid(w) and"),
        (46,"key.len!=5 or","key.len!=5 and"),
        (48,"used>data.len","used>=data.len"),
        (80,"not ct_surface_valid(left) or not ct_surface_valid(right)","false"),
        (85,"ct_surface_compare(w: left, at:, key: right.tail(at))!=0","false"),
        (108,"start>w[1]","start>=w[1]"),
        (108,"length>w[1]-start","length>=w[1]-start"),
    ],
}

def bare(s):
    return re.sub(r"(?m)^from .*\n|^@export_abi\n","",s)

def graph():
    # Prefix each clone's own symbols. Every variant gets just one
    # change. Clean cases share the same prelude and assertion bodies.
    base=Path("vendor/base/text.lsrk").read_text()+"\n"+Path("shared.lsrk").read_text()
    cases=[]
    for name,mutations in FAULTS.items():
        if name=="type_rows":
            source=Path("shared/type_rows.lsrk").read_text()
            tests=Path("shared/test_types.lsrk").read_text()
            case="test_ct_type_exact_end"
        else:
            source=Path("lead/surface_arguments.lsrk").read_text()
            tests=Path("oracle/diagnostic_cases.lsrk").read_text()
            case="test_ct_surface_edges"
        test=re.search(r"(?m)^pub fn "+case+r"\(.*\n(?:\t.*\n)+",tests)[0]
        base+="\n"+bare(source)+"\n"+test
        # The pure record has one definition in the clean provider.
        symbols=re.findall(r"(?m)^(?:pub )?(?:fn|const) (\w+)",source)
        for i,(line,old,new) in enumerate(mutations):
            rows=source.splitlines(keepends=True)
            assert rows[line-1].count(old)==1,(name,line,old)
            rows[line-1]=rows[line-1].replace(old,new)
            variant=bare("".join(rows))
            variant=re.sub(r"(?m)^pub record \w+:\n(?:\t.*\n)+","",variant)
            label=case+"_fault_"+str(i)
            variant+="\n"+test.replace(case,label)
            for symbol in symbols:
                variant=re.sub(r"\b"+symbol+r"\b","variant"+str(i)+"_"+symbol,variant)
            cases.append((label,variant))
    return base+"\n"+"\n".join(code for _,code in cases),[name for name,_ in cases]

def check(ctx):
    stage=ctx.step("type_boundary_faults")
    code,names=graph()
    path=ctx.work/"type_faults.lsrk"
    path.write_text(code)
    verdict=json.loads(ctx.run(ctx.laser,"test",path,"--json",reject=True))
    assert verdict["passed"]==2 and verdict["failed"]==len(names),verdict
    assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    failures=json.dumps(verdict["failures"])
    assert all(re.search(r'\b'+key+r'\b',failures) for key in names),failures
    stage.update(rejected=names,sha256=ctx.sha(path),controls=2,arms=verdict["arms"])
    print("Rejected",len(names),"type boundary mutations")

if __name__=="__main__":
    import run
    check(run)
