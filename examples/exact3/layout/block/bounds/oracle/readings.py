"""Run only when other checks in this lane have finished."""
from run import *
from groups import combined
from traces import capable,clean
import platform

def measure(label,link):
    root=clean(label)
    env={}
    if link:env["RUSTFLAGS"]=f"--extern lb_native={link}/liblb_native.rlib -L dependency={link}"
    log=label+"-instructions.log"
    cmd=["cargo","test",*flags,"--release","--target-dir",tmp/("target-"+label),"-p","exact-layout-block",
         "--test","bounded_runs","--","--ignored","--test-threads=1","--nocapture"]
    try:
        data=run(*cmd,cwd=tmp/label,env=env,log=log)
        failed=False
    except RuntimeError:
        data=(tmp/log).read_bytes()
        failed=True
    totals=re.findall(rb"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",data)
    if not totals:raise RuntimeError("No complete test result in "+log)
    passed,failures,ignored=map(int,totals[-1])
    assert passed+failures==17 and bool(failures)==failed
    names=re.findall(rb"^test ([\w:]+) \.\.\. ",data,re.M)
    assert len(names)==17,names
    errors=[]
    if failed:
        errors=[x.strip().decode() for x in data.rsplit(b"\nfailures:\n",1)[1].split(b"\ntest result:",1)[0].splitlines() if x.strip()]
        assert len(errors)==failures,errors
    summary=dict(passed=passed,failed=failures,ignored=ignored,errors=errors,tests=[x.decode() for x in names],
                 sha256=hashlib.sha256(data).hexdigest(),log=log)
    print(label,summary,flush=True)
    return summary

def readings():
    if not capable():raise SystemExit("The Rust test requires arm64 macOS instruction counters")
    target=Path("bounds/readings.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    owner.mkdir(exist_ok=True)
    result=combined()
    link=binding(combined=True)
    suites={}
    for label,library in (("reference",None),("parity",link)):
        suites[label]=measure(label,library)
    assert pin==compiler_pin()
    report=dict(compiler_pin=pin,combined=result["sha256"],host=platform.platform(),
                rustc=run("rustc","--version").decode().strip(),results=suites,commands=commands)
    target.write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    if any(stats["failed"] for stats in suites.values()):raise SystemExit("Release instruction tests failed. See bounds/readings.json.")
