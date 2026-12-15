import os, re, shutil
from pathlib import Path as P

pkg=P("engine/core-engine")
work=P(os.environ["TMPDIR"])
tree=work/"tree"
rust=P(os.environ["RUST_TREE"])
capture=work/"capture.tsv"

def write(path, data):
    if not path.exists() or path.read_text()!=data:
        path.write_text(data)

def restore():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target",".lake"))
    for rel in (P("Cargo.lock"),pkg/"Cargo.toml"):
        write(tree/rel,(rust/rel).read_text())
    for name in ("lib.rs","origin_hooks.rs","terminal_companion.rs","terminal_reload.rs"):
        rel=pkg/"src"/name
        write(tree/rel,(rust/rel).read_text())
    write(tree/pkg/"build.rs",(rust/pkg/"build.rs").read_text())

def harvest(run):
    restore()
    inputs=(rust/pkg/"src/origin_hooks_tests.rs").read_text()
    helper=inputs[inputs.index("struct Fixed;"):inputs.index("#[test]")]
    for key,source in zip(("COUNT","ACCOUNT","DRAFT"), re.findall('r#"(.*?)"#',inputs,re.S)):
        helper+=f'const {key}: &str = r#"{source}"#;\n'
    terminal=(rust/pkg/"src/terminal_companion.rs").read_text()
    helper+=terminal[terminal.index("    struct Cell;"):terminal.index("    #[test]")]
    fixtures=re.findall(r'let source = (".*?\n");',terminal,re.S)
    assert len(fixtures)==3
    for key,source in zip(("GRID","ABSOLUTE","LIST"),fixtures):
        helper+=f"const {key}: &str = {source};\n"
    tests=tree/pkg/"tests"
    write(tests/"fixtures.in",helper)
    write(tests/"origin_capture.rs",P("oracle/harvest.rs").read_text())
    capture.unlink(missing_ok=True)
    os.environ["ORIGIN_CAPTURE"]=str(capture)
    run("cargo","test","--offline","--locked","-p","exact-core-engine","--features","development","--test","origin_capture",cwd=tree)
    return capture.read_text()

def bench(run):
    text=(rust/pkg/"src/origin_hooks.rs").read_text()
    start=text.index("    pub fn set_platform_dark(")
    write(work/"dark.in","impl Engine {\n"+text[start:text.index("\n    }",start)+6]+"\n}\n")
    shutil.copy("oracle/bench.rs",work)
    run("rustc","--edition=2021","-O","bench.rs","-L","abi","-lstatic=origin",cwd=work)
    code='import subprocess,resource,sys;subprocess.run(["./bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
    print(run("python3","-c",code,cwd=work),end="")

def integrated(run,stage,abi):
    from adapter.install import install
    install(tree,abi)
    command=["cargo","test","--offline","--locked","-p","exact-core-engine","--features","development"]
    os.environ["ORIGIN_CAPTURE"]=str(capture)
    capture.unlink(missing_ok=True)
    run(*command,"--test","origin_capture",cwd=tree)
    assert capture.read_text()==P("oracle/capture.tsv").read_text()
    stage["adapter_vectors"]=len(capture.read_text().splitlines())
    for name,args in [("engine_lib",["--lib"])]:
        output=run(*command,*args,cwd=tree)
        stage[name]=counts(output)
        print(name,stage[name])

def counts(output):
    rows=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",output)
    assert rows and sum(int(a) for a,b,c in rows)
    return dict(zip(["passed","failed","ignored"],[sum(map(int,col)) for col in zip(*rows)]))

def skipped(run,stage,abi):
    # A bypass must change a real oracle answer, even when the remaining
    # adapter still links and calls the library.
    path=tree/pkg/"src/origin_hooks.rs"
    saved=path.read_text()
    try:
        for name,old,new in [
            ("clock_to","match k::ce_clock_to(self.session.is_some(), cutoff_ms).unwrap()","match 17u32"),
            ("set_platform_dark","k::ce_set_platform_dark(&mut self.host.platform_dark, dark).unwrap()","false"),
            ("platform_dark","k::ce_platform_dark(self.host.platform_dark).unwrap()","false"),
        ]:
            assert saved.count(old)==1
            write(path,saved.replace(old,new))
            capture.unlink(missing_ok=True)
            run("cargo","test","--offline","--locked","-p","exact-core-engine","--features","development","--test","origin_capture",cwd=tree)
            assert capture.read_text()!=P("oracle/capture.tsv").read_text(), name
            stage.setdefault("bypasses_refused",[]).append(name)
    finally:
        write(path,saved)

def strings(run,stage):
    shutil.copy("oracle/strings.rs",work)
    run("rustc","--edition=2021","-O","strings.rs","-L","abi","-lstatic=origin",cwd=work)
    n,bad=map(int,run(work/"strings",cwd=work).split())
    assert n>=1000000 and bad>0
    stage["generated"]=dict(per_entry=n,invalid_utf8=bad,entries=["ce_origin_url","ce_origin_keyword"])
