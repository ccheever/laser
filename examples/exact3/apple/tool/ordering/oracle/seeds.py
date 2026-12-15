"""Use disjoint test groups to observe independent fixture mutations."""
import json,os,subprocess
from replay import work,laser

def refuse(body):
    changes=[
        ("test_device_4","if n<=limit: return error.len==0","if n<limit: return error.len==0"),
        ("test_ordering_schema","return texts>0 and cancels==1","return texts>=0 and cancels==1"),
        ("test_schema_styles","src[1]=f32_to_bits(650.0)","src[1]=f32_to_bits(649.0)"),
        ("test_graph_0",'needle: b"exact-core-engine "', 'needle: b"missing-engine "'),
        ("test_launch_3","if tag==12: return 0","if tag==12: return 1"),
        ("test_worlds_2","count+=1\n\treturn -1","count+=2\n\treturn -1"),
        ("test_plist_1","if (flags&16)!=0: let _=ast_put","if (flags&16)==0: let _=ast_put"),
    ]
    for _,before,after in changes:
        assert before in body,before
        body=body.replace(before,after,1)
    (work/"seeds.lsrk").write_text(body)
    env=os.environ.copy()
    if env.get("AT_SDKROOT"): env["SDKROOT"]=env["AT_SDKROOT"]
    proc=subprocess.run([laser,"test","seeds.lsrk","--json","--pilot-fuel","50000000"],env=env,cwd=work,capture_output=True,text=True)
    (work/"seeds.log").write_text(proc.stdout+proc.stderr)
    result=json.loads(proc.stdout)
    assert proc.returncode and result["failed"]>=len(changes) and not result["fuel_exhausted"],result
    for name,_,_ in changes:
        if name not in str(result["failures"]): raise ValueError(name)
    return [name for name,_,_ in changes]
