"""Run from the group root. Only evidence and the committed oracle data live here."""
import json
import os
from pathlib import Path
import platform
import subprocess as sp
import sys
import tempfile
from replay import ratchets

env = os.environ
laser = env["LASER"]
work = Path(env["TMPDIR"])
shared = Path(env.get("WEB_TYPES", "../types.lsrk"))
rust = Path(env.get("RUST_TREE", ".")).resolve()
mode = sys.argv[1] if len(sys.argv)>1 else "check"

def run(*cmd, **kw):
    return sp.check_output(cmd, text=True, **kw)

def test(file):
    p = sp.run([laser, "test", file, "--json"], stdout=sp.PIPE, text=True)
    if p.returncode:
        print(p.stdout[:1800], file=sys.stderr)
        raise SystemExit(1)
    result = json.loads(p.stdout)
    assert result["ok"] and result["passed"] and not result["fuel_exhausted"]
    return result

def source():
    return shared.read_text() + "\n" + Path("chunk_api.lsrk").read_text()

def replay(d, src):
    from contextlib import redirect_stdout
    f = d/"replay.lsrk"
    with f.open("w") as stream, redirect_stdout(stream):
        print(src)
        ratchets()
    return test(f)

def oracle(d):
    core = (rust/"web/src/chunk_api.rs").read_text()
    program = "mod reference {\n" + core[core.index("pub const CONTEXT"):] + "\n}\n"
    (d/"oracle.rs").write_text(program + Path("oracle/ratchets.rs").read_text())
    run("rustc","--edition=2021",d/"oracle.rs","-o",d/"oracle")
    assert run(d/"oracle") == Path("oracle/ratchets.txt").read_text()

def build(d, src):
    entry = d/"chunks.lsrk"
    entry.write_text(src)
    command = [laser,"build",entry,"--lean","--release","--json"]
    native = json.loads(run(*command,"--static-lib",d/"libchunks.a","--emit-abi",d/"abi"))
    wasm = json.loads(run(*command,"--target=wasm32","--wasm-export","laser_web_check_chunk_ratchets","-o",d/"chunks.wasm"))
    assert native["ok"] and wasm["ok"]
    return dict(command="laser build chunks.lsrk --release --lean --static-lib libchunks.a --emit-abi abi",
                approved=native["lean_approved"], residual=native["portable_k"]["residual_sites"],
                wasm32_bytes=wasm["wasm_bytes"])

def main(d):
    src = source()
    if mode=="replay":
        print(replay(d,src))
        return
    evidence = dict(compiler=env["K_PIN"], exact3=env["EXACT3_PIN"], host=platform.platform(),
                    rustc=run("rustc","--version").strip())
    oracle(d)
    evidence["rung1"] = build(d,src)
    if mode=="bench":
        code = (d/"oracle.rs").read_text().split("use reference::*")[0]
        code += 'include!("abi/chunks.rs");\n' + Path("oracle/bench.rs").read_text()
        (d/"bench.rs").write_text(code)
        run("rustc","-O","--edition=2021",d/"bench.rs","-L",d,"-lstatic=chunks","-o",d/"bench")
        print(run(d/"bench"),end="")
        return
    result = replay(d,src)
    result.update(command="laser test replay.lsrk --json", oracle="rustc --edition=2021 oracle.rs",
                  vectors=len(Path("oracle/ratchets.txt").read_text().splitlines()))
    evidence["rung2"] = result
    print(json.dumps(evidence,indent=2))
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

with tempfile.TemporaryDirectory(dir=work) as folder:
    main(Path(folder))
