"""Replace bodies only in a scratch checkout. Never modify the original tests."""
from pathlib import Path
import os,re,shutil,subprocess,sys

work=Path(os.environ["LINK_LIB"])
tree=work/"tree"
tool=tree/"apple/tool"
source=Path(os.environ["RUST_TREE"])/"apple/tool"
skip="terminating_an_exited_process_is_done_and_a_refused_signal_is_not"

def suite(name,pkg,args,filters):
    env=os.environ.copy()
    home=work/"home"
    home.mkdir(exist_ok=True)
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    env.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"),
               TMPDIR=os.environ["CARGO_TARGET_DIR"],CARGO_NET_OFFLINE="true")
    cmd=["cargo","test","--offline","--locked","-p",pkg,*args,"--","--test-threads=1",*filters]
    log=work/(name+".log")
    with log.open("w") as out:
        code=subprocess.run(cmd,cwd=tree,stdout=out,stderr=subprocess.STDOUT,env=env).returncode
    text=log.read_text(errors="replace")
    # product_paths invokes its own executable in one test. Only count the outer suite.
    summaries=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",text)
    if "--lib" in args or "--test" in args: summaries=summaries[-1:]
    row=dict(command=" ".join(cmd),status=code,suites=len(summaries))
    for i,key in enumerate(("passed","failed","ignored")):
        row[key]=sum(int(x[i]) for x in summaries)
    print(name,row,flush=True)
    if code or not summaries:
        excerpt=text[text.rfind("---- "):] if "---- " in text else text[-2400:]
        row["output"]=excerpt[-3400:].replace(str(work),"$WORK").replace(str(source),"$RUST_TREE/apple/tool").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR").replace(str(Path.home()),"$HOME")
        row["failures"]=re.findall(r"^test ([\w:]+) \.\.\. FAILED$",text,re.M)
        print(row["output"][-1400:],flush=True)
    return row

def install():
    src=tool/"src/build/swift_link.rs"
    text=src.read_text()
    shutil.copyfile("oracle/adapter/constants.rs",work/"constants.rs")
    subprocess.run(["rustc","--edition=2021","-O","constants.rs","-L",".","-lstatic=link","-o","constants"],cwd=work,check=True)
    (work/"literals.rs").write_bytes(subprocess.check_output(["./constants"],cwd=work))
    text=text[:text.index("impl CapturedInputs")]
    text=text[:text.index("impl swift_hooks::SwiftHooks")] + Path("oracle/adapter/hooks.rs").read_text()+"\n"+text[text.index("#[derive(Default)]"):]
    text=text[:text.rindex("pub(super) fn select_opt_in_hosts")] + text[text.index("pub(super) struct SwiftLinkInputs"):]
    for name in ["facts.rs","verify.rs"]:
        shutil.copyfile("oracle/adapter/"+name,work/name)
    text=text[:text.index("pub(super) fn compile_and_link")] + Path("oracle/adapter/driver.rs").read_text()+"\n"+text[text.index("/// Embed Simulator"):]
    original="if simulator && native_views && !has_account_origin {"
    assert text.count(original)==1
    text=text.replace(original,"if k::at_link_entitle(simulator, native_views, has_account_origin).unwrap() {")
    src.write_text(text+'\npub(super) mod k { include!(concat!(env!("LINK_LIB"), "/abi/link.rs")); }\n')
    shutil.copyfile("oracle/adapter/paths.rs",tool/"src/build/paths.rs")
    shutil.copyfile("oracle/adapter/build.rs",tool/"build.rs")

def restore():
    for path in ["src/build/swift_link.rs","src/build/paths.rs"]:
        shutil.copyfile(source/path,tool/path)
    (tool/"build.rs").unlink(missing_ok=True)

def matched(tests):
    for name,row in tests.items():
        failures=row.get("failures",[])
        if not row["suites"] or len(set(failures))!=row["failed"]:
            return False
        if row["status"]!=(101 if failures else 0):
            return False
        if name.startswith("stock_"):
            continue
        other=tests.get("stock_"+name)
        if not other:
            if failures: return False
            continue
        if any(row[k]!=other[k] for k in ["command","suites","passed","ignored","failed","status"]):
            return False
        if sorted(failures)!=sorted(other.get("failures",[])):
            return False
    return True

def integrated(collect,proof):
    import products,time
    pkg="exact-apple-tool"
    lib=["--lib"]
    paths=["--test","product_paths"]
    cases={
        "assigned":(pkg,lib,["swift_link::tests::","guard_selection::","fold_source_matches_the_selected_sdk"]),
        "paths":(pkg,paths,[]),
        "guard":(pkg,lib,["--ignored","guard_selection::"]),
        "alternate_checkout":(pkg,paths,["--ignored","device_products_"]),
        "device_core":(pkg,paths,["--ignored","on_the_core_"]),
        "library":(pkg,lib,["--skip",skip]),
        "dependent":("exact-macos",["--no-fail-fast"],[]) if sys.platform=="darwin" else ("exact-session-ios",lib,[]),
    }
    tests={}
    try:
        install()
        for path in ["src/build/guard_selection_tests.rs","src/build/swift_link_tests.rs","tests/product_paths.rs"]:
            assert (tool/path).read_bytes()==(source/path).read_bytes()
        collect(True)
        for name,args in cases.items():
            start=time.time_ns()
            tests[name]=suite(name,*args)
            if name=="device_core":
                overlay=products.snapshot(start,time.time_ns())
    finally:
        restore()
    for name,args in cases.items():
        if name=="device_core" or tests[name]["status"]:
            start=time.time_ns()
            tests["stock_"+name]=suite("stock_"+name,*args)
            if name=="device_core":
                reference=products.snapshot(start,time.time_ns())
                proof["rung3"]["bundles"]=products.report(proof,tests[name],tests["stock_"+name],overlay,reference)
    return tests
