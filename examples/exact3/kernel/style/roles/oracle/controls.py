"""One skipped-result control per adapter entry and a check on exact call coverage."""
from pathlib import Path
import os,re,subprocess

def audit(c):
    sources=[Path("roles/oracle")/(name+".rs") for name in ("role","report","session")]
    sources+=list(Path("roles/oracle/adapter").glob("*.rs"))
    required=set(re.findall(r'k::(ks_\w+)\(', '\n'.join(p.read_text() for p in sources)))
    exe=c.target/"integrated/release/examples/roles"
    vector=Path("roles/oracle/vectors.txt").read_bytes()
    diagnostic=subprocess.run([c.target/"stock/release/examples/roles"],capture_output=True,check=True,cwd=c.work).stderr
    assert b"exact: a role resolved at " in diagnostic
    trace=c.work/"trace"
    def invoke(skip):
        trace.write_text("")
        result=subprocess.run([exe],capture_output=True,timeout=30,
            env=dict(os.environ,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),cwd=c.work)
        return set(trace.read_text().splitlines()),result.returncode,result.stdout==vector and result.stderr==diagnostic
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

def inject(dest):
    """Corrupt the return AFTER K ran, at one Rust call site per process."""
    root=dest/"kernel/style/src/style"
    sites=[]
    for path in (root/"roles.rs",root/"roles/session.rs"):
        src=path.read_text()
        def wrap(m):
            label=m[1]+"_"+str(len(sites))
            sites.append(label)
            return '''({
                static ALTER:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
                let value=%s;
                if *ALTER.get_or_init(||std::env::var("KS_AFTER").as_deref()==Ok("%s")) {
                    Default::default()
                } else { value }
            })'''%(m[0],label)
        result=re.sub(r'k::(ks_\w+)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\s*\.unwrap\(\)',wrap,src,flags=re.S)
        assert len(re.findall(r'k::ks_\w+\(',src))==result.count('static ALTER:')
        path.write_text(result)
    return sites

def after(c,sites):
    exe=c.target/"integrated/release/examples/roles"
    stock=subprocess.run([c.target/"stock/release/examples/roles"],capture_output=True,check=True,cwd=c.work)
    reference=stock.stdout
    assert reference==Path("roles/oracle/vectors.txt").read_bytes()
    refused={}
    for site in sites:
        p=subprocess.run([exe],capture_output=True,timeout=30,
                         env=dict(os.environ,KS_AFTER=site),cwd=c.work)
        if p.returncode or p.stdout!=reference or p.stderr!=stock.stderr:
            refused[site]=dict(exit=p.returncode,changed=p.stdout!=reference or p.stderr!=stock.stderr)
    passed=set(sites)-refused.keys()
    print("post-call controls",len(refused),"of",len(sites),"survivors",sorted(passed),flush=True)
    assert not passed
    return dict(entries=len(sites),refused=refused,
                command="KS_AFTER=<site> $CARGO_TARGET_DIR/integrated/release/examples/roles")
