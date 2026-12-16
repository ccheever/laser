"""Disjoint observation points within each mutation pass."""
import json,os,subprocess
from replay import work,laser,complete

# The first pass preserves the original seven faults. Each new fault has
# a distinct witness unaffected by the other changes in its pass.
PASSES=[
    [
        ("test_device_4","if n<=limit: return error.len==0","if n<limit: return error.len==0"),
        ("test_ordering_schema","return texts>0 and cancels==1","return texts>=0 and cancels==1"),
        ("test_schema_styles","src[1]=f32_to_bits(650.0)","src[1]=f32_to_bits(649.0)"),
        ("test_graph_0",'needle: b"exact-core-engine "', 'needle: b"missing-engine "'),
        ("test_launch_3","if tag==12: return 0","if tag==12: return 1"),
        ("test_worlds_2","count+=1\n\treturn count","count+=2\n\treturn count"),
        ("test_plist_1","if (flags&16)!=0: let _=ast_put","if (flags&16)==0: let _=ast_put"),
        ("test_hooks_11","if h.window and h.split:","if h.split:"),
        ("test_hooks_1",'s: b"SceneCanvas.self"', 's: b"WorldView.self"'),
        ("test_hooks_3","let live=h.window and h.abi","let live=false"),
        ("test_scenes_1","if windows!=0: return true","if windows!=0: return false"),
        ("test_preflight_0","if code<2: return 1","if code<=3: return 1"),
    ],
    [
        ("test_launch_schema","rows.at(fallback).tag!=8","rows.at(fallback).tag==8"),
        ("test_launch_0","let value=at_ordering_launch_value(rows:, pool: pool.as_slice())","let value: u32=0"),
        ("test_worlds_10","b: name)<=0: break","b: name)>=0: break"),
        ("test_plist_4","tag!=12 or not at_ordering_has_scheme(data:, name:)","true"),
        ("test_plist_3","list: queries, tag: 22","list: queries, tag: 12"),
        ("test_scheme_0","start=19","start=0"),
        ("test_hooks_0","if h.window:","if not h.window:"),
        ("test_scenes_2","if n==10 and strings.eq_at","if n==11 and strings.eq_at"),
        ("test_scenes_7","bindings[i]==0 and prop==target","bindings[i]==255 and prop==target"),
    ],
    [
        ("test_preflight_2","if code<2: return 1","if code<2: return 2"),
        ("test_plist_0","if not at_ordering_options(id:, rows:, pool: pool.as_slice(), edit data:): return 0","if id.len>0: return 0"),
        ("test_worlds_3","let result=at_ordering_world_map(rows:, pool: pool.as_slice(), edit result_buf:, edit error:)","let result: i32=0"),
        ("test_hooks_2","else if h.worlds:","else if h.worlds and not h.canvas:"),
        ("test_hooks_3","return at_ordering_lifecycle(edit result_buf:)","return true"),
        ("test_scenes_0","bindings[i]==0 and prop==target","bindings[i]==0 and prop!=target"),
    ],
    [
        ("test_scenes_3",'strings.eq_at(i,b"openWindow")','strings.eq_at(i,b"openWindoW")'),
        ("test_scenes_5","bindings[i]==0 and prop==target","bindings[i]==1 and prop==target"),
    ]
]

def refuse(body):
    result=[]
    for index,changes in enumerate(PASSES):
        changed=body
        for _,before,after in changes:
            assert before in changed,before
            changed=changed.replace(before,after,1)
        name="seeds"+str(index)
        (work/(name+".lsrk")).write_text(changed)
        env=os.environ.copy()
        if env.get("AT_SDKROOT"): env["SDKROOT"]=env["AT_SDKROOT"]
        cmd=[laser,"test",name+".lsrk","--json","--pilot-fuel","50000000"]
        proc=subprocess.run(cmd,env=env,cwd=work,capture_output=True,text=True)
        (work/(name+".log")).write_text(proc.stdout+proc.stderr)
        status=json.loads(proc.stdout)
        complete(status,name)
        failed={r["test"] for r in status["failures"]}
        assert proc.returncode and status["failed"]>=len(changes) and not status["fuel_exhausted"],status
        witnesses=[n for n,_,_ in changes]
        assert set(witnesses)<=failed,set(witnesses)-failed
        result.append(dict(command="laser "+" ".join(cmd[1:]),failed=status["failed"],witnesses=witnesses))
        print(name,len(witnesses),"mutations detected",flush=True)
    return result
