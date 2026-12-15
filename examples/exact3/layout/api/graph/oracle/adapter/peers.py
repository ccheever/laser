"""Install peer bindings into the same disposable workspace and Rust crate."""
from pathlib import Path
import ast
from workspace import method

API=Path(__file__).resolve().parents[3]

def install(src):
    lists=API/"lists/oracle"
    folder=lists/"adapter"
    (src/"list_wire.rs").write_bytes((lists/"wire.rs").read_bytes())
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod list_wire;\n")
    for module,adapter,start,mid,end in [
        ("space","space","#[derive(Clone, Copy, Debug, Default, Eq)]","impl ConstraintSpace","/// Values by id"),
        ("lanes","lane_view","/// Stride","/// Persistent chunked","pub(crate) trait LanesTable"),
    ]:
        path=src/(module+".rs")
        stock=path.read_text()
        at=(stock.index("#[derive",stock.index("impl Hash for ConstraintSpace"))
            if module=="space" else stock.index("/// Sparse checkpoint"))
        values=stock[stock.index(start):stock.index(mid)]+stock[at:stock.index(end)]
        path.write_text((folder/(adapter+".rs")).read_text().replace("// VALUES",values))
    (src/"child_list.rs").write_bytes((folder/"child_list.rs").read_bytes())
    # Reuse the text group's installer without importing its separate CLI.
    text=API/"text"
    files=text/"oracle/adapter"
    path=files/"integrate.py"
    tree=ast.parse(path.read_text())
    tree.body=[d for d in tree.body if isinstance(d,ast.FunctionDef) and d.name=="install_lines"]
    env=dict(method=method,FILES=files,HERE=text)
    exec(compile(tree,str(path),"exec"),env)
    env["install_lines"](src)
    for name in ("lanes","space","child_list","lines"):
        path=src/(name+".rs")
        path.write_text(path.read_text().replace("use lists_k::*;", "use graph_k::*;")
                        .replace("use text_k as k;", "use graph_k as k;"))
    # Share the core page directory for the callback and payload tables.
    page=src/"pages.rs"
    original=page.read_text()
    prefix=original[:original.index("const PAGES_PER_CHUNK:")]
    tests=original[original.index("#[cfg(test)]\nmod tests"):]
    body="\n".join((API/"oracle/adapter"/part).read_text() for part in ["marks.rs","pages.rs"])
    page.write_text(prefix+body.replace("layout_k::","graph_k::")+"\n"+tests)

def libraries(work,env):
    import json, re
    from run import run, RUST
    # Cargo 1.100.1 can place every dependency in a separate build directory.
    log=run("cargo","build","--offline","--locked","-p","exact-layout",
            "--message-format=json", cwd=work,env=env,capture=True)
    libs={row["target"]["name"]:Path(f) for row in map(json.loads,log.splitlines())
          if row["reason"]=="compiler-artifact" for f in row["filenames"] if f.endswith(".rlib")}
    deps=sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})
    return libs["exact_layout"],deps

def refusal_probe(work,env,out,joined):
    from run import run, RUST
    crate,deps=libraries(work,env)
    exe=out/("refusal_joined" if joined else "refusal_stock")
    run("rustc","--edition=2024",*deps,f"-Ldependency={out}",f"--extern=exact_layout={crate}",
        Path(__file__).resolve().parents[1]/"refusals.rs","-o",exe,cwd=RUST)
    output=run(exe,capture=True)
    exe.with_suffix(".txt").write_text(output)
    return output

def fixtures(work,env,out):
    import os, re
    from run import run, RUST
    stock=refusal_probe(RUST,os.environ.copy(),out,False)
    joined=refusal_probe(work,env,out,True)
    assert stock==joined, (stock,joined)
    assert stock==(Path(__file__).resolve().parents[1]/"refusals.txt").read_text()
    crate,deps=libraries(work,env)
    flags=["--edition=2024",*deps,f"-Ldependency={out}",f"--extern=graph_k={out}/libgraph_k.rlib"]
    shim=out/"libgraph_fixture.rlib"
    run("rustc",*flags,"--crate-type=rlib","--crate-name=graph_fixture",f"--extern=actual={crate}",
        Path(__file__).with_name("reuse.rs"),"-o",shim,cwd=RUST)
    results={}
    for name in ("publication","reuse"):
        exe=out/("joined_"+name)
        run("rustc",*flags,"--test",f"--extern=exact_layout={shim}",RUST/f"layout/api/tests/{name}.rs","-o",exe,cwd=RUST)
        output=run(exe,"--include-ignored",capture=True)
        summary=re.search(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored",output)
        assert summary and int(summary[1])>0,output
        results[name]=int(summary[1])
    return results,len(stock.splitlines())

def token_probe(work,env,out):
    import os, subprocess
    from run import run, RUST
    answers=out/"token_ids.bin"
    for joined in (False,True):
        crate,deps=libraries(work if joined else RUST,env if joined else os.environ.copy())
        exe=out/("tokens_joined" if joined else "tokens_stock")
        run("rustc","--edition=2024","-Copt-level=3",*deps,f"-Ldependency={out}",f"--extern=exact_layout={crate}",
            Path(__file__).resolve().parents[1]/"tokens.rs","-o",exe,cwd=RUST)
        if not joined:
            with answers.open("wb") as stream:
                subprocess.run([exe],stdout=stream,check=True)
    total=int(run(exe,answers,capture=True))
    assert total>=1_000_000 and answers.stat().st_size==4*total
    print("Opaque break token comparisons",total)
    return total
