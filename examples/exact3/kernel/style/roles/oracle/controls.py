"""One skipped-result control per adapter entry and a check on exact call coverage."""
from pathlib import Path
import os,re,subprocess

def audit(c):
    sources=[Path("roles/oracle")/(name+".rs") for name in ("role","report","session")]
    sources+=list(Path("roles/oracle/adapter").glob("*.rs"))
    required=set(re.findall(r'k::(ks_\w+)\(', '\n'.join(p.read_text() for p in sources)))
    exe=c.target/"integrated/release/examples/roles"
    vector=Path("roles/oracle/vectors.txt").read_bytes()
    trace=c.work/"trace"
    def invoke(skip):
        trace.write_text("")
        result=subprocess.run([exe],capture_output=True,timeout=30,
            env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),cwd=c.work)
        return set(trace.read_text().splitlines()),result.returncode,result.stdout==vector
    names,status,ok=invoke("")
    assert not status and ok and names==required,(status,ok,names-required,required-names)
    failed={}
    for name in sorted(names):
        reached,rc,same=invoke(name)
        assert name in reached
        if rc or not same: failed[name]=dict(exit=rc,changed=not same)
    print("binding controls",len(failed),"of",len(names),"survivors",sorted(names-failed.keys()),flush=True)
    assert names==failed.keys()
    return dict(entries=len(names),refused=failed,command="KS_SKIP_K=<entry> $CARGO_TARGET_DIR/integrated/release/examples/roles")
