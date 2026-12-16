from pathlib import Path
import os, re, shutil, subprocess, json
from .overlay import work,tree,tool,base

def check():
    bindings=(work/"abi/diagnostics.rs").read_text()
    entries=[]
    def inject(m):
        name=m[2]
        entries.append(name)
        return m[1]+f'''
    if std::env::var("DIAG_DISABLED").as_deref()==Ok("{name}") {{
        eprintln!("early return {name}");
        return Ok({-1 if name == "at_qualification_decode" else 0})
    }}'''
    probe=re.sub(r"(pub fn (at_\w+)\([^\n]*\) -> Result<\w+, LaserError> \{)",inject,bindings)
    assert entries and len(entries)==bindings.count("pub fn at_")
    (work/"injected.rs").write_text(probe)
    rows=map(json.loads,(base.parent/"decode.jsonl").read_text().splitlines())
    rich=max((v[3] for v in rows if v[2]),key=len)
    assert "replacements" in rich and "consequences" in rich
    (tool/"examples/diagnostic_valid.json").write_text(rich)
    shutil.copyfile(base/"probe.rs",tool/"examples/diag_probe.rs")
    env=dict(os.environ,DIAG_ROOT=str(work),DIAG_BINDINGS=str(work/"injected.rs"),DIAG_PROBE_ONLY="1")
    env.pop("EXACT_HOURLY_SWIFT_CACHE",None)
    cmd=["cargo","build","--offline","--locked","-p","exact-apple-tool","--example","diag_probe","--message-format=json"]
    r=subprocess.run(cmd,cwd=tree,capture_output=True,text=True,env=env)
    if r.returncode:
        print(r.stdout[-3000:],r.stderr[-900:])
        raise RuntimeError("probe failed to build")
    exe,=[row["executable"] for row in map(json.loads,r.stdout.splitlines()) if row.get("executable")]
    timed=[]
    for name in [""]+entries:
        # A disabled entry may also leave a caller waiting on K forever:
        # an answer that never comes is not Rust's answer either.
        try:
            case=subprocess.run([exe],cwd=tree,env=dict(env,DIAG_DISABLED=name),capture_output=True,text=True,timeout=300)
        except subprocess.TimeoutExpired as e:
            if not name: raise
            timed.append(name)
            continue
        if not name and case.returncode: raise RuntimeError(case.stderr)
        if name and (not case.returncode or f"early return {name}" not in case.stderr):
            raise RuntimeError(f"adapter bypass survived: {name}\n{case.stderr[-800:]}")
    return dict(command=" ".join(cmd),refused=entries,timed_out=timed)
