"""Replay Rust signature and route loans under the three test arms and Wasm."""
import json
from pathlib import Path
import pieces
import providers

VECTORS=Path("oracle/provider-vectors.txt")
TESTS=Path("oracle/provider_tests.lsrk")
BRANCH=Path("oracle/branch_tests.lsrk")

def program(lit):
    support=pieces.select([(Path("vendor/base/text.lsrk"),["base_scalar","base_validate"]),
                           (Path("algebra/support.lsrk"),["ct_ag_result"]),
                           (providers.PLAN,["PLAN_NONE"])])
    table=Path("routes/table.lsrk").read_text()
    src=providers.augment("\n".join((support,pieces.route(),table)))+"\n"+TESTS.read_text()
    rows=VECTORS.read_text().splitlines()
    assert len(rows)==69
    reader=json.JSONDecoder()
    for i,row in enumerate(rows[:63]):
        _,name,minimum,rest=row.split(" ",3)
        params,n=reader.raw_decode(rest)
        result=json.loads(rest[n:])
        src+=f"""
@export_abi
pub fn test_ct_signature_{i}() -> bool:
	let id=ct_plan_call({lit(name.encode())})
	if id!={i}: return false
	if ct_plan_arity(id)!={int(minimum)*2**32+len(params)}: return false
"""
        for j,param in enumerate(params):
            src+=f"\tif not ct_test_spec(id:,pos: {j},expected: {lit(param.encode())}): return false\n"
        src+=f"\treturn ct_test_spec(id:,pos: 4294967295,expected: {lit(result.encode())})\n"
    for i,row in enumerate(rows[66:]):
        words,n=reader.raw_decode(row)
        pool,m=reader.raw_decode(row,n+1)
        fields=json.loads(row[m:])
        assert rows[63+i].startswith("route fields "+json.dumps(fields)+" Some(")
        expected=b"".join(len(f.encode()).to_bytes(4,"little")+f.encode() for f in fields)
        src+=f"""
@export_abi
pub fn test_ct_loan_{i}() -> bool:
	var p:FixedArray[u32,{len(words)}]=fixed_new()
"""
        for j,v in enumerate(words):src+=f"\tp[{j}]={v}\n"
        src+=f"\treturn ct_test_fields(p: p.as_slice(),pool: {lit(pool.encode())},expected: {lit(expected)},first: {lit(fields[0].encode())},count: {len(fields)})\n"
    return src+"\n"+BRANCH.read_text()

def check(ctx):
    ctx.report["entry"]="./check.sh inputs"
    ctx.build_reference()
    ctx.compile_rust("provider_vectors",*[x for name in ["contract_syntax","exact_plan","exact_route"] for x in ("--extern",ctx.external(name))])
    assert ctx.run("./provider_vectors")==VECTORS.read_text()
    path=ctx.work/"input_tests.lsrk"
    path.write_text(program(ctx.lit))
    ctx.report["inputs"]={str(p):ctx.sha(p) for p in [*providers.FILES,VECTORS,TESTS,BRANCH,
        Path("oracle/provider_vectors.rs"),Path("oracle/provider_exercise.rs"),Path("routes/oracle/table_input.rs")]}
    ctx.report["source"]=ctx.sha(path)
    native=json.loads(ctx.run(ctx.laser,"test",path.name,"--json"))
    assert native["passed"]==68 and set(native["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    ctx.report.update(arms=native["arms"],passed=native["passed"])
    print("Native provider tests",native["passed"],flush=True)
    ctx.report["native"]=ctx.verify(path.name)
    ctx.report["wasm32"]=ctx.verify(path.name,"--target=wasm32")
    ctx.run(ctx.laser,"build",path.name,"--lean","--release","--target=wasm32","-o","input.wasm")
    assert int(ctx.run("node",ctx.root/"oracle/wasm.js","input.wasm"))==native["passed"]
    assert ctx.sha(Path(ctx.laser))==ctx.report["compiler_sha256"]
    if ctx.pin_file.is_file():assert ctx.pin_file.read_text().strip()==ctx.pin
    print("Wasm provider tests",native["passed"],flush=True)
    (ctx.work/"input-evidence.json").write_text(json.dumps(ctx.report,indent=2)+"\n")
