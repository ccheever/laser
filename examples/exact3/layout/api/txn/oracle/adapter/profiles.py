"""Compare the real post-panic state with overflow and debug set independently."""
from pathlib import Path
import subprocess

def settings(env,checked,debug=None):
    flags=env.get("RUSTFLAGS","")+" --check-cfg=cfg(txn_checked) -C overflow-checks="+("on" if checked else "off")
    if checked: flags+=" --cfg txn_checked"
    if debug is not None: flags+=" -C debug-assertions="+("on" if debug else "off")
    return dict(env,RUSTFLAGS=flags.strip())

def compare(reference,stock,work,adapted):
    fixture=Path(__file__).with_name("range.rs").read_bytes()
    command=["cargo","test","--offline","--locked","-p","exact-layout","--lib",
             "txn_range_profile","--","--nocapture"]
    def observe(tree,env):
        path=tree/"layout/api/src/incremental/rollback.rs"
        original=path.read_bytes()
        try:
            path.write_bytes(original+fixture)
            p=subprocess.run(command,cwd=tree,env=env,text=True,capture_output=True)
            if p.returncode:
                print(p.stderr[-2200:],p.stdout[-900:])
                p.check_returncode()
            rows=[x for x in p.stdout.splitlines() if x.startswith("TXN overflow ")]
            assert len(rows)==2,rows
            return rows
        finally:
            path.write_bytes(original)
    adapted=adapted.copy()
    adapted.pop("TXN_TRACE",None)
    results=[]
    for checked,debug in [(False,True),(True,False)]:
        expected=observe(reference,settings(stock,checked,debug))
        actual=observe(work,settings(adapted,checked,debug))
        print("overflow",checked,"debug",debug,expected,actual,flush=True)
        assert expected==actual,(checked,debug,expected,actual)
        results.append(dict(checked=checked,debug=debug,observations=actual))
    assert results[0]["observations"]!=results[1]["observations"]
    return dict(command=" ".join(command),profiles=results)
