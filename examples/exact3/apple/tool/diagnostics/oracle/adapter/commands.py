"""Compare the actual CLI streams with a fixed argv[0] and elapsed clock."""
import json
import os
import re
import subprocess
from .overlay import work, tree, tool
from inputs import commands

def capture():
    command=["cargo","build","--offline","--locked","-p","exact-apple-tool",
             "--bin","exact-apple-tool","--message-format=json"]
    env=dict(os.environ,DIAG_ROOT=str(work),DIAG_BINDINGS=str(work/"abi/diagnostics.rs"),
             DIAG_PROBE_ONLY="1")
    result=subprocess.run(command,cwd=tree,env=env,text=True,capture_output=True)
    if result.returncode:
        raise RuntimeError(result.stdout[-2000:]+result.stderr[-500:])
    exe,=[v["executable"] for v in map(json.loads,result.stdout.splitlines()) if v.get("executable")]
    rows=[]
    for args in commands(tool/"src")+[["build","simulator","--app","foo/🌍","core"],
                                    ["test","device","quotes\"\t\\\n"]]:
        r=subprocess.run(["exact-apple-tool",*args],executable=exe,cwd=tree,env=env,capture_output=True)
        envelope=json.loads(r.stdout)
        assert r.returncode==envelope["exit_code"] and r.returncode!=0
        assert isinstance(envelope["receipt"]["elapsed_ms"],int)
        wire,n=re.subn(rb'"elapsed_ms":[0-9]+(?=\}\}\n$)',b'"elapsed_ms":0',r.stdout)
        assert n==1
        rows.append([args,r.returncode,wire.decode(),r.stderr.decode()])
    rows.append([None,*bare(exe,env)])
    return rows

def bare(exe,env):
    """Start the tool with argc 0, which execve allows on macOS. Linux 5.18
    and later supply one empty argument instead; both reach Rust's skip(1)."""
    import ctypes, tempfile
    libc=ctypes.CDLL(None,use_errno=True)
    c_env=(ctypes.c_char_p*(len(env)+1))(*[f"{k}={v}".encode() for k,v in env.items()],None)
    argv=(ctypes.c_char_p*1)(None)
    actions=ctypes.create_string_buffer(512)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        out,err=os.path.join(tmp,"out"),os.path.join(tmp,"err")
        assert libc.posix_spawn_file_actions_init(actions)==0
        for fd,path in ((1,out),(2,err)):
            assert libc.posix_spawn_file_actions_addopen(actions,fd,path.encode(),os.O_WRONLY|os.O_CREAT|os.O_TRUNC,0o600)==0
        pid=ctypes.c_int()
        here=os.getcwd()
        os.chdir(tree)
        try:
            rc=libc.posix_spawn(ctypes.byref(pid),str(exe).encode(),actions,None,argv,c_env)
        finally:
            os.chdir(here)
        libc.posix_spawn_file_actions_destroy(actions)
        assert rc==0,os.strerror(rc)
        _,status=os.waitpid(pid.value,0)
        code=os.waitstatus_to_exitcode(status)
        stdout,stderr=open(out,"rb").read(),open(err,"rb").read()
    envelope=json.loads(stdout)
    assert code==envelope["exit_code"] and code!=0
    wire,n=re.subn(rb'"elapsed_ms":[0-9]+(?=\}\}\n$)',b'"elapsed_ms":0',stdout)
    assert n==1
    return [code,wire.decode(),stderr.decode()]

def compare(original):
    actual=capture()
    assert len(actual)==len(original)
    for a,b in zip(original,actual):
        if a!=b:
            raise ValueError(f"CLI differs\nRust {a}\nK {b}")
    print("CLI streams and exit codes",len(actual),flush=True)
    return dict(command="cargo build --offline --locked -p exact-apple-tool --bin exact-apple-tool --message-format=json",
                passed=len(actual),normalized=["argv[0]","receipt.elapsed_ms"])
