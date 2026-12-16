"""Exercise the real adapter in an isolated build with per-binding faults."""
import json
import os
from pathlib import Path
import re
import subprocess


def instrument(src):
    entries=[]
    def change(m):
        head,name,body=m.groups()
        if name=="ses_paint_publish":
            return m[0] # host_edits consumes this scalar export directly
        entries.append(name)
        replacement="Default::default()"
        if name=="ses_jobs_lines":
            replacement="u64::MAX"
        return head+f"""
    if !std::thread::panicking() && std::env::var("JOBS_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("JOBS_SKIP {name}");
        return Err(LaserError::ContractViolation);
    }}
"""+body+f"""
    if !std::thread::panicking() {{ eprintln!("OBSERVED {name}"); }}
    if !std::thread::panicking() && std::env::var("JOBS_REPLACE").as_deref()==Ok("{name}") {{
        eprintln!("JOBS_REPLACE {name}");
        return Ok({replacement});
    }}
    Ok(out_ret)
}}"""
    pattern=r"^(pub fn (ses_\w+)\([^\n]*\) -> Result<[^\n]*> \{)([\s\S]*?\n)    Ok\(out_ret\)\n\}"
    result=re.sub(pattern,change,src,flags=re.M)
    assert entries and len(entries)+1==src.count("pub fn ses_")
    return result,entries


def controls(run,tree,env,report):
    session=tree/"session"
    binding=session/"ses_bindings/lib.rs"
    before={binding:binding.read_text()}
    injected,names=instrument(before[binding])
    checks=[]
    tests=("handles::jobs_runtime::workers","paint_requests::jobs_runtime::paint")
    def build(stock):
        for module,probe in [("handles","runtime"),("paint_requests","runtime_paint")]:
            path=session/"src"/(module+".rs")
            if path not in before:
                before[path]=path.read_text()
            pristine=Path(env["RUST_TREE"])/path.relative_to(tree)
            src=pristine.read_text() if stock else before[path]
            path.write_text(src+"\n"+Path("oracle/adapter",probe+".rs").read_text())
        out=run("cargo","test","--offline","--locked","-p","exact-session","--lib","--no-run",
                "--message-format=json",cwd=tree,env=env)
        messages=[json.loads(line) for line in out.splitlines()]
        exe,=[m["executable"] for m in messages if m.get("executable") and m["target"]["name"]=="exact_session"]
        return exe
    try:
        def exercise(test,**flags):
            p=subprocess.run([exe,test,"--exact","--nocapture"],cwd=session,env={**env,**flags},
                             text=True,capture_output=True,timeout=180)
            called=set(re.findall(r"OBSERVED (ses_\w+)",p.stderr))
            if not flags:
                assert p.returncode==0 and "1 passed;" in p.stdout,(test,p.stderr[-1200:])
            return p,called
        def answer(test):
            p,called=exercise(test)
            reply,=re.findall(r"^ANSWER (.+)$",p.stderr,re.M)
            return reply,called
        exe=build(True)
        expected={test:answer(test)[0] for test in tests}
        report["original_answers"]=expected
        binding.write_text(injected)
        exe=build(False)
        cases={}
        for test in tests:
            reply,called=answer(test)
            assert reply==expected[test],(test,reply,expected[test])
            cases.update({symbol:test for symbol in called})
        assert set(cases)==set(names),set(names)^set(cases)
        for name in names:
            for key in ("JOBS_SKIP","JOBS_REPLACE"):
                p,called=exercise(cases[name],**{key:name})
                fired=f"{key} {name}" in p.stderr.splitlines()
                refused=fired and p.returncode!=0 and (name in called)==(key=="JOBS_REPLACE")
                checks.append(dict(entry=name,case=cases[name],fault=key,refused=refused))
                if not refused:
                    print("survived",checks[-1],flush=True)
        report["binding_controls"]=checks
        print(sum(c["refused"] for c in checks),"of",len(checks),"actual adapter faults refused",flush=True)
        return all(c["refused"] for c in checks)
    finally:
        for path,source in before.items():
            path.write_text(source)
