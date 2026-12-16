"""Run from the group root. Only evidence and the committed oracle data live here."""
import csv
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess as sp
import sys
import tempfile
from replay import ratchets, vectors, closures, semantic
import link
import integrate
import mutations
import re

env = os.environ
laser = env["LASER"]
work = Path(env["TMPDIR"])
shared = Path(env.get("WEB_TYPES", "../types.lsrk"))
rust = Path(env.get("RUST_TREE", ".")).resolve()
mode = sys.argv[1] if len(sys.argv)>1 else "check"

if mode not in ("check","full","differential","replay","js-replay","joined","mutant","mutant-all","mutate","bench","large","repro","diagnostic","unsupported"):
    sys.exit(f"unknown chunks check: {mode}")
if mode=="check":
    with Path("coverage.csv").open() as stream:
        if any(int(row["rung"])>=3 for row in csv.DictReader(stream)):
            mode="full"

def run(*cmd, **kw):
    return sp.check_output(cmd, text=True, **kw)

def test(file):
    p = sp.run([laser, "test", file, "--json"], stdout=sp.PIPE, text=True)
    if p.returncode:
        print(p.stdout[:1800], file=sys.stderr)
        raise SystemExit(1)
    result = mutations.complete(file, p.stdout)
    assert result["ok"] and result["passed"] and not result["fuel_exhausted"]
    return result

def source(d, selection=None):
    shutil.copyfile(shared,d/"types.lsrk")
    for path in Path("vendor/base").glob("*.lsrk"):
        shutil.copyfile(path,d/path.name)
    files = [Path(name) for name in Path("order").read_text().splitlines()]
    if selection and selection!="chunk_stream":
        files=[f for f in files if f.stem not in ("chunk_stream","digest")]
    if selection=="chunk_stream":
        files=[f for f in files if f.stem not in ("chunk_semantic","chunk_diagnostic","unicode","chunk_js","chunk_closure")]
    elif selection and selection not in ("chunk_semantic","chunk_diagnostic"):
        files=[f for f in files if f.stem not in ("chunk_semantic","chunk_diagnostic","unicode")]
        if selection=="chunk_api":
            return ('from "types.lsrk" import WebFunctionSpan, WebChunkRatchetError\n'+Path("chunk_api.lsrk").read_text()).expandtabs(2)
        if selection in ("chunk_policy","chunk_documents"):
            files=[f for f in files if f.stem not in ("chunk_closure","chunk_js")]
    text="\n".join(f.read_text() for f in files).expandtabs(2)
    if Path("vendor/base/digest.lsrk") in files:
        text=text.replace('from "digest.lsrk" import base_sha256\n','')
    return text

def fixture(d, src, selection):
    from contextlib import redirect_stdout
    f = d/"replay.lsrk"
    with f.open("w") as stream, redirect_stdout(stream):
        print(src)
        if mode!="js-replay" and selection in (None,"chunk_api"): ratchets()
        if mode!="js-replay" and selection in (None,"chunk_policy","chunk_documents"): vectors()
        if selection in (None,"chunk_js","chunk_closure"): closures()
        if selection in (None,"chunk_semantic","chunk_diagnostic") and mode!="js-replay": semantic()
        if selection in (None,"chunk_stream") and mode!="js-replay" and Path("oracle/stream.py").exists():
            from stream import stream_tests
            stream_tests()
    f.write_text(f.read_text().expandtabs(2))
    return f

def fingerprint(selection):
    import hashlib
    with tempfile.TemporaryDirectory(dir=work) as folder:
        d=Path(folder)
        fixture(d,source(d,selection),selection)
        digest=hashlib.sha256()
        for f in sorted(d.glob("*.lsrk")):
            digest.update(f.name.encode()+b"\0"+f.read_bytes()+b"\0")
        return digest.hexdigest()

def replay(d, src):
    f=fixture(d, src, env.get("MUTATING_CHUNK") if mode in ("mutant","mutant-all") else None)
    if mode=="mutant": return mutations.probe(d,laser,f)
    return test(f)

def oracle(d):
    libs=link.libraries(rust)
    assert (rust/"web/src/chunk_api.rs").read_bytes()==bytes.fromhex(Path("oracle/ceiling.txt").read_text())
    for name in ("ratchets","vectors","closure","stream"):
        program=link.header(rust)+Path(f"oracle/{name}.rs").read_text()
        if name=="ratchets": program+=link.ratchet_cases(rust)
        if name=="vectors": program+=link.policy_cases(rust)
        if name=="closure": program+=link.closure_cases(rust)
        path=link.compile_rs(d,rust,libs,name,program)
        assert run(path) == Path(f"oracle/{name}.txt").read_text(), name
    code = "mod wire { use exact_static_web::chunk_api as reference;\n"
    code += Path("oracle/adapter/oxc.rs").read_text()+Path("oracle/semantic.rs").read_text()+"} fn main(){wire::run()}"
    assert run(link.compile_rs(d,rust,libs,"semantic",code)) == Path("oracle/semantic.txt").read_text()
    run("rustc","--edition=2021","-O","oracle/unicode.rs","-o",d/"unicode")
    assert run(d/"unicode")==Path("unicode.lsrk").read_text()
    return libs

def build(d, src):
    entry = d/"chunks.lsrk"
    entry.write_text(src)
    command = [laser,"build",entry,"--lean","--release","--json"]
    native = json.loads(run(*command,"--static-lib",d/"libchunks.a","--emit-abi",d/"abi"))
    exports = []
    for name in re.findall(r"^pub fn (web_\w+)",src,re.M):
        exports.extend(["--wasm-export","laser_"+name])
    wasm = json.loads(run(*command,"--target=wasm32",*exports,"-o",d/"chunks.wasm"))
    assert native["ok"] and wasm["ok"]
    return dict(command="laser build chunks.lsrk --release --lean --static-lib libchunks.a --emit-abi abi",
                approved=native["lean_approved"], residual=native["lean_total"]-native["lean_approved"],
                wasm32_bytes=(d/"chunks.wasm").stat().st_size)

def joined(d):
    script = """import json, sys
from pathlib import Path
sys.path.insert(0,"oracle")
from join import build
d=Path(sys.argv[1])
log={}
build(["embed","chunks"],d,log)
(d/"joined.json").write_text(json.dumps(log))
"""
    sp.run([sys.executable,"-B","-c",script,d],cwd="..",check=True)
    return json.loads((d/"joined.json").read_text())

def save(evidence):
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

def main(d):
    src = source(d,env.get("MUTATING_CHUNK") if mode in ("mutant","mutant-all") else None)
    if mode in ("repro","diagnostic","unsupported"):
        from replay import literal
        program=Path("repro/reference.rs").read_text()
        expected=run(link.compile_rs(d,rust,link.libraries(rust),"reference",program),mode)
        print(expected,flush=True)
        name="escaped" if mode=="repro" else mode
        fixture=Path(f"repro/{name}.lsrk").read_text()
        if mode in ("diagnostic","unsupported"):
            fixture+="pub fn test_web_chunks_parser_diagnostic() -> bool:\n"
            fixture+=f"\treturn web_chunks_diagnostic_equal({literal(expected.encode())})\n"
        file=d/(name+".lsrk")
        file.write_text(src+fixture.expandtabs(2))
        print(test(file))
        return
    if mode=="mutate":
        campaign=mutations.campaign(work,fingerprint)
        print(json.dumps(campaign,indent=2))
        if campaign["findings"]: raise SystemExit(1)
        return
    if mode=="joined":
        return joined(d)
    if mode in ("replay","js-replay","mutant","mutant-all"):
        print(replay(d,src))
        return
    evidence = dict(compiler=env["K_PIN"], exact3=env["EXACT3_PIN"], host=platform.platform(),
                    rustc=run("rustc","--version").strip())
    print(run("python3","../../base/refresh.py","vendor/base"))
    libs=oracle(d)
    evidence["rung1"] = build(d,src)
    if mode=="large":
        integrate.link(d)
        evidence["large"]=integrate.generate(d,rust,libs,"large")
        print(json.dumps(evidence,indent=2))
        Path("oracle/large-evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
        return
    if mode=="bench":
        core=(rust/"web/src/chunk_api.rs").read_text()
        code="mod reference {\n"+core[core.index("pub const CONTEXT"):]+"\n}\n"
        code += 'include!("abi/chunks.rs");\n' + Path("oracle/bench.rs").read_text()
        (d/"bench.rs").write_text(code)
        run("rustc","-O","--edition=2021",d/"bench.rs","-L",d,"-lstatic=chunks","-o",d/"bench")
        print(run(d/"bench"),end="")
        return
    result = replay(d,src)
    result.update(command="laser test replay.lsrk --json", oracle="cargo build --offline --locked -p exact-static-web + rustc -O ratchets.rs, vectors.rs, closure.rs, semantic.rs and stream.rs",
                  vectors=sum(len(Path(f"oracle/{name}.txt").read_text().splitlines()) for name in ("ratchets","vectors","closure","semantic","stream")))
    exports = []
    for name in re.findall(r"^pub fn (test_web_\w+)",(d/"replay.lsrk").read_text(),re.M):
        exports.extend(["--wasm-export","laser_"+name])
    run(laser,"build",d/"replay.lsrk","--release","--lean","--target=wasm32",*exports,"-o",d/"replay.wasm")
    result["wasm32_passed"]=int(run("node","oracle/wasm.mjs",d/"replay.wasm"))
    assert result["wasm32_passed"]==result["passed"]
    result["mutations"]=mutations.refuse(d,laser)
    integrate.link(d)
    (result["adapter_bypasses_refused"],result["adapter_rust_bypasses_refused"],
     result["adapter_corrupt_results_refused"],result["adapter_discarded_results_refused"],
     result["generated_ratchets"])=integrate.adapter_probe(d,rust,libs)
    assert result["generated_ratchets"]>=1000000
    probes=list(integrate.adapter_probe(d,rust,libs,pages=True))
    assert len(probes)==4 and min(probes)>0
    result["paged_adapter_refusals"]=dict(zip(("skipped","forwarded","corrupted","discarded"),probes))
    result["wide_inputs"]=integrate.generate(d,rust,libs,"wide")
    result["fragmented_header"]=integrate.generate(d,rust,libs,"header",pages=True)
    result["generated_per_paged_policy_entry"]=integrate.generate(d,rust,libs,pages=True)
    assert result["generated_per_paged_policy_entry"]>=1000000
    result["scale_us_rust_then_adapter"]=integrate.generate(d,rust,libs,"scale")
    result["generated_per_policy_entry"]=integrate.generate(d,rust,libs)
    assert result["generated_per_policy_entry"]>=1000000
    result["generated_per_closure_entry"]=integrate.generate_js(d,rust,libs)
    assert result["generated_per_closure_entry"]>=1000000
    result["generated_per_oxc_adapter_entry"]=result["generated_per_closure_entry"]
    result["generated_standalone_block_diagnostics"]=result["generated_per_closure_entry"]
    result["generated_comparisons"]=(
        result["generated_ratchets"] + 7*result["generated_per_policy_entry"]
        + 7*result["generated_per_paged_policy_entry"]
        + result["generated_standalone_block_diagnostics"]
        + 3*result["generated_per_closure_entry"] + 3*result["generated_per_oxc_adapter_entry"])
    evidence["rung2"] = result
    save(evidence)
    if mode in ("check","full"):
        evidence["joined"]=joined(d)
        evidence["joined"]["command"]="./check.sh joined"
        evidence["gate"]="./check.sh full" if mode=="full" else "./check.sh"
        evidence["adapter_scope"]=["chunk_api.rs","chunk_policy.rs","chunk_closure.rs (Oxc parser and semantic queries in Rust)"]
        save(evidence)
        from concurrent.futures import ThreadPoolExecutor
        with ThreadPoolExecutor(max_workers=1) as pool:
            campaign=pool.submit(mutations.campaign,work,fingerprint)
            if mode=="full":
                evidence["rung3"]=integrate.integrated(d,rust,work)
                save(evidence)
            result["kmutate"]=campaign.result()
    print(json.dumps(evidence,indent=2))
    save(evidence)

    if result.get("kmutate",{}).get("findings"): raise SystemExit(1)
    if any(x["code"] or not x["passed"] for x in evidence.get("rung3",{}).values()):
        raise SystemExit(1)

with tempfile.TemporaryDirectory(dir=work) as folder:
    main(Path(folder))
