"""Exercise session failure paths in a small join for quick fault checks."""
import json
from pathlib import Path
import re
import subprocess
from run import LASER, OUT, build, run

SEEDS=[
    ("replace epoch","draft[at+2]=answers[n+i]","draft[at+2]=row[at+2]"),
    ("standing prefix","draft[11]=row[11]","draft[11]=0"),
    ("accepted serial","draft[4]=q.serial","draft[4]=0"),
    ("accepted hold","action: 2, id: as_u64(q.fresh)","action: 2, id: as_u64(q.old)"),
    ("accept stale space","if answers[n+i]!=(LA_OBS_SOME|row[at+2])","if false"),
    ("accept saturated hold","if count==0xffffffff: return false","if false: return false"),
    ("undo space","if edges.token.present:\n\t\tlet _=la_break_interner_release","if false:\n\t\tlet _=la_break_interner_release"),
    ("restore unused log","log[at+i]=prior[i]","log[at+i]=log[at+i]"),
    ("restore unused snapshot","saved[start+i]=old[i]","saved[start+i]=saved[start+i]"),
    ("restore absent row","present=live\n\tlog[at+4]=0","present=true\n\tlog[at+4]=0"),
    ("restore used cursor","used=count\n\tt.undo=next.undo","used=used\n\tt.undo=next.undo"),
    ("snapshot index","used=count\n\treturn 1","used=0\n\treturn 1"),
    ("save capacity","used==saved.len/LA_OBS_WORDS or slots.len<4","used<=saved.len/LA_OBS_WORDS or slots.len<4"),
    ("repeated release","if action==4: count=count-1","if action==4: count=count"),
    ("last release","if count==1: needed=needed+1","if count==1: needed=needed"),
    ("restore snapshot","present=live\n\tlog[at+4]=0","present=false\n\tlog[at+4]=0"),
    ("consume saved row","saved[start+i]=0","saved[start+i]=1"),
    ("wrong generation","log[at+1]!=la_tree_pack(key)","false"),
    ("intrinsic epoch","answers[n+i]=epoch","answers[n+i]=as_u64(as_u32(epoch))"),
    ("intrinsic size","x: sizes.min_content, y: sizes.max_content","x: sizes.min_content, y: sizes.min_content"),
    ("intrinsic release","if (answers[i]>>32)==2:","if (answers[i]>>32)==3:"),
    ("intrinsic order","edit answers:, n:, prefix: i)","edit answers:, n:, prefix: 0)"),
    ("retain rollback","let _=la_exclusion_space_interner_release(edit a: exclusions, id: ex.id)","let _=la_exclusion_space_interner_release(edit a: exclusions, id: ex.id+1)"),
    ("missing space","retained=0x100000000|as_u64(space)","retained=0"),
    ("wrong prefix","let j=prefix-1-i","let j=i"),
    ("discard mismatch","let equal=la_parent_summary_eq(style:, a: before, b: after)","let equal=true"),
    ("refuse exact FIFO","if not la_graph_room(fifo:, count: needed): return false","if not la_graph_room(fifo:, count: needed+1): return false"),
    ("drop last hold","if slots[p+3]==1: needed=1","if slots[p+3]==1: needed=0"),
    ("duplicate install","q.action=0","q.action=LA_TXN_INSTALL"),
    ("absent payload","dst[21]=la_session_present(f.exclusions_out)","dst[21]=la_graph_optional(f.exclusions_out)"),
    ("exact capacity","if words>as_u64(dst.len)","if words>=as_u64(dst.len)"),
    ("vertical position","flows[at+2]=la_session_raw(o.static_position.y)","flows[at+2]=la_session_raw(o.static_position.x)"),
    ("writing mode","dst[3]=as_u64(style.writing.mode)","dst[3]=as_u64(style.writing.direction)"),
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
    assert len(tests)>=14
    path=OUT/"session_test.lsrk"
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
    wasm=OUT/"session_test.wasm"
    build(path,"wasm32",["-o",wasm])
    run("node","oracle/session.mjs",wasm,*tests)
    return {"tests":len(tests),"wasm32":len(tests),"mutations":result}


if __name__=="__main__":
    print(check())
