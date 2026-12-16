from pathlib import Path
import os, re, shutil, subprocess, sys, json

skip="terminating_an_exited_process_is_done_and_a_refused_signal_is_not"
pkg="exact-apple-tool"
tool=Path("apple/tool")
src=tool/"src/build"
work=Path(os.environ["CORE_WORK"]).resolve()
tree=work/"tree"

def suite(label,package,opts,filters=()):
    cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p",package,*opts,"--","--test-threads=1",*filters]
    e=os.environ.copy()
    e.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    e.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    home=work/"home"
    home.mkdir(exist_ok=True)
    e.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"),
             TMPDIR=str(work.parent),CARGO_NET_OFFLINE="true",CORE_TRACE=str(work/(label+".calls")))
    log=work/(label+".log")
    Path(e["CORE_TRACE"]).unlink(missing_ok=True)
    with log.open("w") as f:
        r=subprocess.run(cmd,cwd=tree,env=e,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text(errors="replace")
    results=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",text)
    if "--lib" in opts: results=results[-1:]
    if "--test" in opts:
        # A child process inside compile_products prints its own summary.
        results=[m for m in results if int(m[4])==0]
    row=dict(command=" ".join(cmd),exit=r.returncode,suites=len(results))
    for i,key in enumerate(["passed","failed","ignored","measured","filtered"]):
        row[key]=sum(int(x[i]) for x in results)
    row["failures"]=sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED$",text,re.M)))
    if r.returncode:
        excerpt=text[text.rfind("---- "):] if "---- " in text else text[-2000:]
        row["output"]=excerpt[-2400:].replace(str(work),"$WORK").replace(str(work.parent),"$TARGET")
    print(label,row,flush=True)
    (work/(label+".json")).write_text(json.dumps(row,indent=2))
    return row

def runs(prefix):
    return [
        suite(prefix+"-core",pkg,["--lib"],["build::core_product::tests::","selection::tests::tier2::"]),
        suite(prefix+"-external",pkg,["--test","counted_loader","--test","compile_products"]),
        suite(prefix+"-library",pkg,["--lib"],["--skip",skip]),
        suite(prefix+"-dependent","exact-macos",[]) if sys.platform=="darwin" else suite(prefix+"-dependent","exact-session-ios",["--lib"])
    ]



def install():
    base=Path("oracle/adapter")
    srcdir=tree/src
    rust=Path(os.environ["RUST_TREE"])
    original=(rust/src/"core_product.rs").read_text()
    def part(start,end):
        i=original.index(start)
        return original[i:original.index(end,i)]
    # Retain only type layouts, named constants and the two test fixture
    # constructors. No production function is copied into the linked module.
    pieces=[part("use super::*;","impl Own {"),part("pub(super) struct Selected","fn product_for("),
            part("const OPENS:","/// Core products with images"),
            part("const DIRECTORY:", "fn core_archive_args("),
            part("#[derive(Clone, Debug)]\npub struct CoreArchivePlan","impl CoreArchivePlan {")]
    for unit in ["bridge","selection","products","archive"]:
        pieces.append((base/(unit+".rs")).read_text())
    pieces.append(original[original.index('#[cfg(test)]\n#[path = "core_product_tests.rs"]'):])
    (srcdir/"core_product.rs").write_text("\n".join(pieces))
    shutil.copyfile(base/"tier.rs",srcdir/"tier2_plan_check.rs")
    shutil.copyfile(base/"build.rs",tree/tool/"build.rs")
    for path in (src/"core_product_tests.rs",tool/"tests/compile_products.rs",tool/"tests/counted_loader.rs"):
        assert (tree/path).read_bytes()==(rust/path).read_bytes()

if __name__=="__main__":
    if sys.argv[1]=="linked": install()
    runs(sys.argv[1])

def instrument(name):
    # Observe successful returns in the generated binding. A call that
    # traps before the generated status check does not count.
    p=work/name
    code=p.read_text()
    active=None
    output=[]
    for line in code.splitlines(True):
        m=re.match(r"pub fn ((?:at_core_|at_build_target_|loader_)\w+)\(",line)
        if m: active=m[1]
        if active and line.strip()=="Ok(out_ret)":
            output.append("""
    if let Some(path)=std::env::var_os("CORE_TRACE") {
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        file.write_all(b"%s\\n").unwrap();
    }
"""%active)
            active=None
        output.append(line)
    p.with_name("observed.rs").write_text("".join(output))
