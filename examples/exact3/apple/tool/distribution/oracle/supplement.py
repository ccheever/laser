"""Additional vectors for integration inputs and the first sweep's surviving mutations."""
from pathlib import Path
import hashlib, json, os, re, subprocess, sys
from cases import archives, literal, build_cases, replay, count_tests, output
from join import join
from sweep import sweep

def tests(data):
    for case in archives(data):
        yield case.replace("test_archive_", "test_metadata_")
    for case in replay(data["assets"]):
        yield case.replace("test_", "test_journey_")
    for case in build_cases(data):
        if "test_canonical_0(" in case:
            yield case.replace("test_canonical_0(", "test_journey_config(")
    yield """
pub fn test_archive_has_no_bundle_options() -> bool:
	var j: FixedArray[u64,20]=fixed_new()
	if at_distribution_begin_archive(edit j: j.as_mut_slice())!=0: return false
	return j[17]==0 and j[16]==0

pub fn test_private_writer_success() -> bool:
	var w=AtDistributionWriter(n: 0,emit: 1)
	var dst: FixedArray[u8,3]=fixed_new()
	if not at_distribution_bytes(edit w:,edit dst: dst.as_mut_slice(),s: b"a"): return false
	if not at_distribution_decimal(edit w:,edit dst: dst.as_mut_slice(),x: 10): return false
	return w.n==3 and dst.as_slice().eq_at(0,b"a10")
"""

def joined(data,work,env):
    folder=work/"joined"
    env=dict(env,AT_WORK=str(work))
    cmd=[sys.executable,"-B","-c","import sys; sys.path.insert(0,'oracle'); import combined; combined.build(['diagnostics','symbols','distribution'])"]
    report=subprocess.check_output(cmd,cwd="..",env=env,text=True)
    a,n=map(int,re.search(r"Lean (\d+)/(\d+)",report).groups())
    print(report,flush=True)
    cases=[output(f"live_{i}",f"at_ledger_live_symbols(s: {literal(raw)}",want)
           for i,(raw,want) in enumerate(data["maps"])]
    path=folder/"live.lsrk"
    path.write_text((folder/"apple_join.lsrk").read_text()+"".join(cases))
    command=[env["LASER"],"test",path.name,"--json"]
    p=subprocess.run(command,cwd=folder,env=env,capture_output=True,text=True)
    if p.returncode: print(p.stdout[-800:],p.stderr[-800:])
    p.check_returncode()
    got=json.loads(p.stdout)
    assert got["ok"] and got["passed"]==len(cases)==2 and [x["status"] for x in got["entries"]]==["complete"]
    return dict(command="combined.build(['diagnostics','symbols','distribution']) and laser test live.lsrk --json",
                approved=a,residual=n-a,passed=got["passed"])

def mutations(data,work,refresh):
    result=sweep(refresh)
    extra=list(tests(data))
    saved=json.loads(Path("oracle/private.json").read_text())
    extra.append(output("template",f'at_auth_hooks(callback: {literal(saved["hooks"][0][0])}',saved["hooks"][0][1]))
    code="".join(extra).replace("pub fn test_","@export_abi\npub fn test_")
    original=join()
    src=work/"extra.lsrk"
    wasm=work/"extra.wasm"
    def check(text,expected=None):
        src.write_text(text+code)
        subprocess.run([os.environ["LASER"],"build",src,"--release","--lean","--target=wasm32","-o",wasm],check=True,capture_output=True)
        p=subprocess.run(["node","oracle/wasm.js",wasm,str(count_tests(extra))],capture_output=True,text=True,timeout=12)
        if not expected:
            if p.returncode: print(p.stderr[-800:])
            p.check_returncode()
        else:
            assert p.returncode and "Error: laser_test_"+expected in p.stderr,(expected,p.stderr)
    check(original)
    outstanding=[]
    refused=0
    def variants(file,lineno,old,new,expect):
        block=Path(file).read_text()
        assert original.count(block)==1
        lines=block.splitlines(keepends=True)
        line=lines[lineno-1]
        offsets=[m.start() for m in re.finditer(re.escape(old),line)]
        assert offsets
        for i in offsets:
            lines[lineno-1]=line[:i]+new+line[i+len(old):]
            check(original.replace(block,"".join(lines)),expect)
        return len(offsets)
    verified=0
    for row in result.pop("survivors"):
        name,num=row["file"],int(row["line"])
        assert row["result"]=="SURVIVED"
        if (name,num) in {("archive.lsrk",86),("writer.lsrk",42),("bootstrap.lsrk",78)}:
            outstanding.append(f"{name}:{num}")
            continue
        expect={"archive.lsrk":"metadata_0","jobs.lsrk":"archive_has_no_bundle_options","writer.lsrk":"private_writer_success"}[name]
        verified+=variants(name,num,row["was"],row["became"],expect)
        refused+=1
    assert sorted(outstanding)==sorted(["archive.lsrk:86","writer.lsrk:42"]+["bootstrap.lsrk:78"]*4)
    verified+=variants("templates.lsrk",4,"sign-in hooks","sign-in Xooks","template")
    return dict(**result,additional_refused=refused,additional_variants_including_template=verified,
                additional_sha256=hashlib.sha256(code.encode()).hexdigest(),equivalent=outstanding)
