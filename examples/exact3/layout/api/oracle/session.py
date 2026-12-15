"""Exercise session failure paths in a small join for quick fault checks."""
import json
from pathlib import Path
import re
import subprocess
from run import LASER, OUT, build, run

SEEDS=[
    ("retain rollback","let _=la_exclusion_space_interner_release(edit a: exclusions, id: ex.id)","let _=la_exclusion_space_interner_release(edit a: exclusions, id: ex.id+1)"),
    ("missing space","retained=0x100000000|as_u64(space)","retained=0"),
    ("wrong prefix","let j=prefix-1-i","let j=i"),
    ("discard mismatch","let equal=la_parent_summary_eq(style:, a: before, b: after)","let equal=true"),
    ("refuse exact FIFO","if not la_graph_room(fifo:, count: needed): return false","if not la_graph_room(fifo:, count: needed+1): return false"),
    ("drop last hold","if slots[p+3]==1: needed=1","if slots[p+3]==1: needed=0"),
    ("duplicate install","q.action=0","q.action=LA_TXN_INSTALL"),
    ("cancel twice","q.action!=LA_TXN_INSTALL: return false","q.action!=LA_TXN_RELEASE: return false"),
]


def focused():
    # Keep the transitive definitions of the tests, in production order.
    full=(OUT/"combined.lsrk").read_text()+"\n"+Path("oracle/boundary.lsrk").read_text()
    pattern=r"^(?:@[^\n]+\n)*(?:pub )?(?:fn|record|sum|slab|const|owner) (\w+)"
    declarations=list(re.finditer(pattern,full,re.M))
    blocks={m[1]:full[m.start():n.start() if n else None]
            for m,n in zip(declarations,declarations[1:]+[None])}
    pending=[name for name in blocks if name.startswith("test_la_session_")]
    tests=pending.copy()
    keep=set()
    while pending:
        name=pending.pop()
        if name not in keep:
            keep.add(name)
            calls=set(re.findall(r"\b\w+\b",blocks[name]))
            pending.extend((calls & blocks.keys())-keep)
    return "\n".join(s for k,s in blocks.items() if k in keep),tests


def check():
    source,tests=focused()
    assert len(tests)>=5
    path=OUT/"session-test.lsrk"
    result={}
    for name,old,new in [("control","",""),*SEEDS]:
        assert not old or source.count(old)==1,(name,source.count(old))
        path.write_text(source.replace(old,new) if old else source)
        p=subprocess.run([LASER,"test",path,"--target=native64","--json"],
                         capture_output=True,text=True)
        report=json.loads(p.stdout)
        assert report["passed"]+report["failed"]==len(tests),(name,report)
        assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        if not old:
            assert not p.returncode and report["passed"]==len(tests),report
        else:
            assert p.returncode>0 and report["failed"] and report["passed"],(name,report)
            result[name]=report["failed"]
        print("session",name,report["passed"],report["failed"],flush=True)
    path.write_text(source)
    wasm=OUT/"session-test.wasm"
    build(path,"wasm32",["-o",wasm])
    run("node","oracle/session.mjs",wasm,*tests)
    return {"tests":len(tests),"wasm32":len(tests),"mutations":result}


if __name__=="__main__":
    print(check())
