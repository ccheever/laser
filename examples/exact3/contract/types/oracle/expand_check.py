"""Differential tests at the checker and normalized syntax boundary."""
import json
from pathlib import Path
import shutil

PROVIDER=Path("vendor/contract/syntax/aa4e82d684")

def stage(ctx,output):
    inputs=[*sorted(PROVIDER.glob("*.lsrk")),Path("inputs/expansion.lsrk")]
    for p in inputs: shutil.copy(p,ctx.work)
    harness=Path("oracle/test_expansion.lsrk")
    inputs.extend([harness,Path("oracle/expansion.rs"),Path(__file__),Path("oracle/expansion.js"),Path("oracle/expansion-vectors.txt")])
    ctx.report["inputs"]={str(p.resolve().relative_to(ctx.root)):ctx.sha(p) for p in inputs}
    assert output==Path("oracle/expansion-vectors.txt").read_text()
    cases=[]
    for line in output.splitlines():
        src,*fields=line.split()
        op,status,ambiguous,instances,captured,roots,names,errors=map(int,fields)
        cases.append([src,op,status,ambiguous,instances,captured,roots,names,errors])
    assert len(cases)==11 and sum(c[-1] for c in cases)==2
    assert sum(c[3] for c in cases)==1
    assert [c[2] for c in cases]==[0]*8+[4]*3
    ctx.report["reference"]=cases
    src=cases[0][0]
    cases=cases+[[src,op,status,0,0,0,0,0,0] for op,status in [(7,3),(11,3),(12,3),(9,2)]]
    program=wasm=harness.read_text()
    for i,(src,op,status,ambiguous,instances,captured,roots,names,_) in enumerate(cases):
        invocation=f"ct_expansion_case(src: {ctx.lit(bytes.fromhex(src))}, operation: {op}, status: {status}, ambiguous: {ambiguous}, instances_expected: {instances}, captured: {captured}, roots: {roots}, names: {names}, edit scratch:)"
        wasm+=f"""
@export_abi
pub fn ct_expansion_{i}(edit scratch: Slice[u64]) -> bool:
  return {invocation}
"""
        program+=f"""
pub fn test_ct_expansion_{i}() -> bool:
  var scratch: FixedArray[u64,4096]=fixed_new()
  return {invocation.replace("edit scratch:", "edit scratch: scratch.as_mut_slice()")}
"""
    (ctx.work/"wasm_probe.lsrk").write_text(wasm)
    (ctx.work/"probe.lsrk").write_text(program)

def check(ctx):
    ctx.report["entry"]="./check.sh expansion"
    ctx.build_reference()
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",ctx.root/"oracle/expansion.rs",
            *ctx.dependencies(),"--extern",ctx.external("contract_syntax"),"-o",ctx.work/"expansion",cwd=ctx.rust)
    stage(ctx,ctx.run("./expansion"))
    entry="probe.lsrk"
    print("Expansion vectors staged",flush=True)
    native=json.loads(ctx.run(ctx.laser,"test",entry,"--json"))
    assert native["passed"]==15 and set(native["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    ctx.report.update(arms=native["arms"],passed=native["passed"])
    print("Native expansion",native["passed"],flush=True)
    ctx.report["native"]=ctx.verify(entry)
    entry="wasm_probe.lsrk"
    ctx.report["wasm32"]=ctx.verify(entry,"--target=wasm32")
    ctx.run(ctx.laser,"build",entry,"--lean","--release","--target=wasm32","-o","expansion.wasm")
    assert int(ctx.run("node",ctx.root/"oracle/expansion.js","expansion.wasm"))==native["passed"]
    assert ctx.sha(Path(ctx.laser))==ctx.report["compiler_sha256"]
    if ctx.pin_file.is_file():assert ctx.pin_file.read_text().strip()==ctx.pin
    print("Wasm expansion",native["passed"],flush=True)
    (ctx.work/"expansion-evidence.json").write_text(json.dumps(ctx.report,indent=2)+"\n")
