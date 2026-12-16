"""Reuse the admission recorder and the exact status fixture generator."""
import json, os, shutil
from pathlib import Path

def install(parent,tool,work):
    path=tool/"src/admit.rs"
    original=Path(os.environ["RUST_TREE"])/"apple/tool/src/admit.rs"
    assert path.read_bytes()==original.read_bytes()
    recording=parent/"admission/oracle"
    shutil.copyfile(recording/"adapter/loans.rs",work/"loans.rs")
    helpers=(recording/"harvest.rs").read_text().split("mod originals {")[0]
    views=(parent/"selection/oracle/adapter/views.rs").read_text().split("// cp_ancestor_nodes")[0]
    status=(tool/"tests/accessibility/status.rs").read_text()
    gen=status[status.index("fn inert_source("):status.index("fn inert_descendants(")]
    gen+=status[status.index("fn status_products("):status.index("fn alert_receipts(")]
    gen=gen.replace("Product)>>", "())>>").replace("build::build_app_from(options, name, &path)?","fixture(name, &path)")
    assert "build_app_from" not in gen and "fixture(name, &path)" in gen
    gen=gen.replace('include_str!("','include_str!("../tests/accessibility/')
    source=helpers+"\nmod views {\n"+views+"}\nuse crate::{Result as AccessResult,build::Options};\n"
    source+=gen.replace("-> Result<Vec","-> AccessResult<Vec")+Path("oracle/plans.rs").read_text()
    (tool/"src/access_sample.rs").write_text(source)
    path.write_text(path.read_text()+'\n#[cfg(test)]\n#[path="access_sample.rs"]\nmod access_sample;\n')

def harvest(ctx):
    import devices
    devices.setup(ctx)
    install(ctx.parent,ctx.tool,ctx.work)
    try:
        log,row=ctx.run("plans_oracle",ctx.cargo+["--lib","--","admit::access_sample::access_inputs","--nocapture","--test-threads=1"],cwd=ctx.tree)
        assert "1 passed;" in log
        trees=[json.loads(x.split("ACCESS_TREE ",1)[1]) for x in log.splitlines() if "ACCESS_TREE [" in x]
        ctx.check_vectors("trees",trees)
        row.update(tree_vectors=len(trees))
        entries=[]
        for line in log.splitlines():
            if "FIXTURE [" in line:
                entries.append(json.loads(line.split("FIXTURE ",1)[1]))
            if "ADMISSION [" in line:
                _,op,origin,links,p,replies,answer,_=json.loads(line.split("ADMISSION ",1)[1])
                if op=="menu": continue
                assert op=="check" and not origin and links and len(entries[-1])==7
                entries[-1].extend([p,replies,answer])
        assert all(len(x)==10 for x in entries)
        ctx.check_vectors("plans",entries)
        row.update(vectors=len(entries),rejected=sum(bool(x[-1]) for x in entries))
    finally:
        shutil.copyfile(Path(os.environ["RUST_TREE"])/"apple/tool/src/admit.rs",ctx.tool/"src/admit.rs")
        shutil.copyfile(Path(os.environ["RUST_TREE"])/"apple/tool/src/simulator.rs",ctx.tool/"src/simulator.rs")
        (ctx.tool/"src/access_sample.rs").unlink()

def cases(ctx):
    result=[]
    for i,(name,bindings,pool,spans,text,alerts,ids,p,log,answer) in enumerate(ctx.rows("plans")):
        def data(x): return ctx.lit(bytes.fromhex(x))
        n=int.from_bytes(bytes.fromhex(p[:8]),"little")
        size=len(answer)//2
        result.append(f"""
// {name}
pub fn test_access_plan_{i}() -> bool:
	facets fuel
	let bindings={data(bindings)}
	if at_selection_alerts(bindings:, pool: {data(pool)}, spans: {data(spans)}, text: {data(text)})!={str(alerts).lower()}: return false
	if at_selection_test_identifiers(bindings)!={str(ids).lower()}: return false
	var f: FixedArray[u32,{n}]=fixed_new()
	var ends: FixedArray[u32,{n}]=fixed_new()
	var shape: FixedArray[u32,{3*n+10}]=fixed_new()
	var dst: FixedArray[u8,{max(1,size)}]=fixed_new()
	let status=at_check_ios_plan(p: {data(p)}, log: {data(log)}, origin: false, links: true, edit f: f.as_mut_slice(), edit ends: ends.as_mut_slice(), edit shape: shape.as_mut_slice(), edit dst: dst.as_mut_slice())
	return status=={size} and dst.as_slice().eq_at(0,{data(answer)})
""")
    return "".join(result)
