"""Check each targeted edit against its own unmodified vector slice first."""
import hashlib,json,os,subprocess,sys
from pathlib import Path
import sweep
from run import scratch,commands,compiler_pin
import section

records=Path(__file__).parent/"sweeps/seeds.json"
def install():
    saved=json.loads(records.read_text()) if records.exists() else {}
    if "digest" in saved: saved={}
    baseline=set()
    original=section.test
    entries={key:(before,after) for key,before,after in sweep.plan["mutations"]}
    modules={n:sweep.fragment(sweep.group/(n+".lsrk")) for n in sweep.tags}
    helper=Path(section.__file__).parent/"fast_replay.py"
    def test(source,name,failure=False):
        if not failure: return original(source,name)
        old,new=entries[name]
        module,=[n for n,text in modules.items() if old in text]
        base,unit=sweep.prepare(module)
        clean=(base/"support.txt").read_text()+unit.read_text()+(base/"replay.txt").read_text()
        assert clean.count(old)==1
        fault=clean.replace(old,new)
        key=hashlib.sha256(compiler_pin().encode())
        for data in [clean.encode(),fault.encode(),helper.read_bytes(),Path(__file__).read_bytes(),Path(sweep.__file__).read_bytes()]:
            key.update(hashlib.sha256(data).digest())
        digest=key.hexdigest()
        previous=saved.get(name,{})
        if previous.get("digest")==digest and previous.get("failed",0)>0:
            commands.append("checked cached mutation "+name)
            return previous["failed"]
        def fast(text):
            (base/"seed.lsrk").write_text(text)
            # Exceptions during build/link are infrastructure errors.
            script="from fast_replay import *; sys.exit(86 if run(Path('seed.lsrk'))==1 else 0)"
            r=subprocess.run([sys.executable,"-c",script],cwd=base,
                env=dict(os.environ,TE_BASE=str(base),PYTHONPATH=str(helper.parent)))
            assert r.returncode in (0,86)
            return r.returncode
        if module not in baseline:
            assert not fast(clean)
            baseline.add(module)
        if fast(fault):
            count=1
            commands.append("fixed vector refusal "+name)
        else:
            count=original(source,name,True)
        assert count>0
        saved[name]=dict(module=module,digest=digest,failed=count)
        records.write_text(json.dumps(saved,indent=2,sort_keys=True)+"\n")
        return count
    section.test=test
