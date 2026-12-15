"""Exercise private functions of the pinned crate in the scratch workspace."""
import json,os,re,subprocess
from pathlib import Path
from replay import work,compiled
import fixture

COMMAND=["cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","--no-run","--message-format=json"]

def archive():
    code=fixture.sources()+Path("oracle/observe.lsrk").read_text()
    (work/"launch_check.lsrk").write_text(code)
    return compiled("launch_check","--static-lib","liblaunch_check.a","--emit-abi","launch-abi")

def compile_oracle(tree):
    src=tree/"apple/tool/src"
    parent=src/"build.rs"
    sibling=src/"ordering_oracle.rs"
    script=src.parent/"build.rs"
    tests=(src/"launch_link_tests.rs").read_text()
    # Borrow both Contract source literals, preserving every Rust escape.
    def source(name):
        match=re.search(r'let '+name+r'_plan = contract::compile\(\s*("(?:[^"\\]|\\.)*")',tests)
        return match[1]
    literals='const HELLO_INPUT: &str = '+source("hello")+';\nconst MULTI_INPUT: &str = '+source("multi")+';\n'
    original=parent.read_bytes()
    assert not sibling.exists() and not script.exists() and b'mod ordering_oracle;' not in original
    try:
        sibling.write_text(Path("oracle/launch.rs").read_text()+literals+Path("oracle/launch_generated.rs").read_text())
        parent.write_bytes(original+b'\n#[cfg(test)]\n#[path = "ordering_oracle.rs"]\nmod ordering_oracle;\n')
        script.write_text(Path("oracle/adapter/build.rs").read_text().replace("ordering","launch_check"))
        print(" ".join(COMMAND),flush=True)
        proc=subprocess.run(COMMAND,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        msgs=[json.loads(line) for line in proc.stdout.splitlines() if line.startswith("{")]
        log=proc.stderr+"\n".join(m["message"]["rendered"] for m in msgs if m["reason"]=="compiler-message")
        (work/"launch-build.log").write_text(log)
        if proc.returncode: raise RuntimeError(log[-3500:])
        bins=[m["executable"] for m in msgs if m.get("executable") and m["target"]["name"]=="exact_apple_tool"]
        assert len(bins)==1,bins
        return bins[0]
    finally:
        parent.write_bytes(original)
        sibling.unlink(missing_ok=True)
        script.unlink(missing_ok=True)

def harvest(tree):
    build=archive()
    binary=compile_oracle(tree)
    vectors=work/"launch.actual"
    counts=work/"launch-counts.json"
    vectors.unlink(missing_ok=True)
    counts.unlink(missing_ok=True)
    commands=[]
    def run(name,skip=""):
        args=["--exact","build::ordering_oracle::"+name,"--test-threads=1"]
        command=("ORDER_SKIP="+skip+" " if skip else "")+"$TEST "+" ".join(args)
        print(command,flush=True)
        commands.append(command)
        env=dict(os.environ,ORDERING_VECTORS=str(vectors),ORDERING_COUNTS=str(counts),ORDER_SKIP=skip)
        process=subprocess.run([binary,*args],cwd=tree/"apple/tool",env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/("launch-"+(skip or name)+".log")).write_text(process.stdout)
        if skip:
            label={"schema":"schema","scenes":"scenes","observe":"length"}[skip]
            if not process.returncode or not re.search(label+r" \d+ \[",process.stdout):
                raise RuntimeError("undetected bypass "+skip+"\n"+process.stdout[-1400:])
        elif process.returncode or "1 passed; 0 failed" not in process.stdout:
            raise RuntimeError(process.stdout[-3000:])
    run("harvest")
    if vectors.read_bytes()!=Path("oracle/launch_cases.lsrk").read_bytes():
        raise ValueError("launch vector mismatch")
    skipped=["schema","observe","scenes"]
    for name in skipped: run("generated",name)
    run("generated")
    generated=json.loads(counts.read_text())
    assert min(generated["valid"]+generated["invalid"],generated["scenes"])>=1_000_000
    result=dict(build=build,command=" ".join(COMMAND),runs=commands,generated=generated,
        bypass_refused=skipped,vectors=vectors.read_text().count("pub fn test_"))
    (work/"launch-result.json").write_text(json.dumps(result,indent=2))
    return result
