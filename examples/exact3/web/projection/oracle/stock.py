"""Run after the library build, using Cargo's reported dependency paths."""
from pathlib import Path
import json, os, tempfile

def linked(run, work, stage):
    manifest=Path(os.environ["RUST_TREE"])/"Cargo.toml"
    log=run("cargo","build","--offline","--locked","-p","exact-static-web",
            "--manifest-path",manifest,"--message-format=json")
    libs=set()
    web=plan=None
    for line in log.splitlines():
        row=json.loads(line)
        for name in row.get("filenames",[]):
            path=Path(name)
            if path.suffix in (".rlib",".so",".dylib"):
                libs.add(path.parent)
                if row["target"]["name"]=="exact_static_web":
                    web=path
                if row["target"]["name"]=="exact_plan" and path.suffix==".rlib":
                    plan=path
    assert web
    args=work/"stock.args"
    args.write_text("".join("-L\n"+str(d)+"\n" for d in sorted(libs)))
    run("rustc","--edition=2021","oracle/stock.rs","@"+str(args),
        "--extern","exact_static_web="+str(web),"-L",work,"-lstatic=projection","-o",work/"stock")
    with tempfile.TemporaryDirectory(dir=work) as temp:
        os.environ["STOCK_JOB"]=temp
        stage["published_titles"]=int(run(work/"stock"))
        assert stage["published_titles"]==4
    from painted import references
    assert plan
    references(manifest.parent,work)
    run("rustc","-O","--edition=2021","oracle/painted.rs","@"+str(args),
        "--extern","exact_plan="+str(plan),"-L",work,"-lstatic=projection","-o",work/"painted")
    vectors=work/"painted.jsonl"
    vectors.write_text(run(work/"painted","vectors"))
    assert vectors.read_bytes()==Path("oracle/painted.jsonl").read_bytes()
    stage["painted_vectors"]=len(vectors.read_text().splitlines())
    assert stage["painted_vectors"]==32
    stage["painted_wasm"]=int(run("node","oracle/painted.mjs",work/"projection.wasm",vectors))
    assert stage["painted_wasm"]==stage["painted_vectors"]*3
    stage["painted_native"]=int(run(work/"painted"))
    assert stage["painted_native"]>=1_000_000
