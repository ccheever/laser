import os, platform, hashlib, subprocess, sys, json, shutil, shlex, tempfile, re
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor, ProcessPoolExecutor
import multiprocessing

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).absolute()
work = target / "archive"
work.mkdir(parents=True, exist_ok=True)
os.environ.update(CARGO_NET_OFFLINE="true",RUST_TEST_THREADS="2",TMPDIR=str(work), CARGO_PROFILE_TEST_DEBUG="0", CARGO_PROFILE_DEV_DEBUG="0")
laser = os.environ["LASER"]
abi = work / "abi"
ws = work / "workspace"
src = work / "port.lsrk"
mode = sys.argv[1:] or ["all"]
pin = "K_PIN" if os.environ.get("K_PIN") else "LASER_PIN"
report = dict(compiler_pin=subprocess.check_output(["printenv",pin],text=True).strip(),
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    rust_pin=os.environ.get("EXACT3_PIN") or os.environ["RUST_PIN"],
    rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
    tools=["printenv "+pin,"rustc --version"],host=platform.platform())
assert report["rustc"].startswith("rustc 1.100.1 ")
section = report["rung1"] = {}

def run(*args, cwd=root, fail=False):
    cmd=shlex.join(list(map(str,args))).replace(str(target),"$CARGO_TARGET_DIR").replace(laser,"$LASER")
    section.setdefault("commands",[]).append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    log=next((x.with_suffix(".log") for x in args
              if isinstance(x,Path) and x.name.startswith("fault") and x.suffix==".lsrk"),work/"last.log")
    log.write_text(p.stdout)
    if fail is None: return p.returncode,p.stdout
    if bool(p.returncode)!=fail:
        if args[:2]==(laser,"test"):
            try:
                reply=json.loads(p.stdout)
            except ValueError:
                pass
            else:
                failures=[f["test"] for f in reply["failures"]]
                errors=[entry["error"] for entry in reply["entries"] if entry["status"]!="complete"]
                raise RuntimeError(f"{log} failed tests {failures}, entry errors {errors}")
        raise RuntimeError(p.stdout[-4000:])
    return p.stdout

from assembly import join, library, providers, bodies
from probes import check_queries, query_bindings
from identity import fingerprint

def build(raw):
    check=run("python3","../../base/refresh.py","vendor/base")
    section["base"]={Path(x.split("\t")[0]).name:x.split("\t")[-1] for x in check.splitlines() if "\t" in x}
    print("base matches",section["base"],flush=True)
    section["mutation_inputs_sha256"]=fingerprint()
    assert Path("vendor/studio/board.lsrk").read_bytes()==Path("../../studio/api/board.lsrk").read_bytes()
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",raw,re.M)
    assert len(set(names))==len(names), "duplicate joined declaration"
    section.update(declarations=len(names),source_sha256=hashlib.sha256(raw.encode()).hexdigest())
    src.write_text(library(work))
    section["providers"]={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in providers}
    section["native_source_sha256"]=hashlib.sha256(src.read_bytes()).hexdigest()
    if abi.exists(): shutil.rmtree(abi)
    proof=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    section.update(ok=True,approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

def oracle():
    tree=Path(os.environ["RUST_TREE"]).absolute()
    rust=(tree/"session/src/abandoned.rs").read_text()
    report["source_sha256"]=hashlib.sha256(rust.encode()).hexdigest()
    fixture=rust.split("    use super::*;\n")[-1].split("    #[test]")[0]
    code="use exact_session::api;\nmod reference {\n"+rust+"\nuse super::ffi;\n"+fixture+Path("oracle/harvest.rs").read_text()
    code+="\nmod values {\n"+Path("oracle/adapter/values.rs").read_text()+"\n}\n"+Path("oracle/codec.rs").read_text()
    code+=Path("oracle/generated.rs").read_text()+Path("oracle/bulk.rs").read_text()
    code+=Path("oracle/pages.rs").read_text()
    code+=Path("oracle/resident.rs").read_text()
    code+=Path("oracle/queries.rs").read_text()
    adapter=Path("oracle/adapter/store.rs").read_text().replace("use archive_ffi as k;","use crate::ffi as k;")
    adapter=adapter.replace("mod values;", "mod values {\n"+Path("oracle/adapter/values.rs").read_text()+"\n}")
    assert adapter.count("k::ses_archive_route(s, words, bytes)")==1
    paged=adapter.replace("k::ses_archive_route(s, words, bytes)","k::ses_archive_route(s, u32::MAX.into(), bytes)")
    code+='\n}\nmod ordinary {\n'+adapter+'\n}\nmod paged {\n'+paged+'\n}\ninclude!(env!("SES_BINDINGS"));\nfn main(){ reference::run() }\n'
    if ws.exists():
        # Restore every source before installing a new adapter, even when
        # a previous run stopped midway. Preserve Cargo artifacts.
        shutil.rmtree(ws)
    shutil.copytree(tree,ws,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    (ws/"session/src/abandoned.rs").touch()
    main=ws/"session/examples/harvest.rs"
    main.parent.mkdir(exist_ok=True)
    main.write_text(code)
    harness=work/"query-bindings.rs"
    harness.write_text(query_bindings((abi/"port.rs").read_text()))
    os.environ["SES_BINDINGS"]=str(harness)
    run("cargo","rustc","--offline","--locked","-p","exact-session","--example","harvest","--",
        "-Copt-level=3","-L",abi,"-lstatic=port",cwd=ws)
    # Cargo test compiles every example without the private -lstatic
    # flags. Remove only the injected example before running stock.
    main.unlink()
    return target/"debug/examples/harvest"

def replay(raw,path,fail=False):
    path.write_text(raw)
    reply=json.loads(run(laser,"test",path,"--pilot-fuel","300000000","--json",fail=fail))
    assert reply["test_report_version"]==2 and not reply["entry_errors"]
    entry,=reply["entries"]
    assert entry["path"]==str(path) and entry["status"]=="complete",entry.get("error")
    assert len(entry["tests"])==reply["passed"]+reply["failed"]>0
    if fail:
        assert reply["failed"]>0
    else:
        assert reply["ok"] and reply["passed"]==raw.count("pub fn test_")>0
        assert set(reply["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return reply

def bench(exe):
    rows=[]
    for i in range(9):
        pair={}
        for arm in (["k","rust"] if i%2 else ["rust","k"]):
            ns,checksum,count,kib=map(int,subprocess.check_output([exe,"bench",arm]).split())
            pair[arm]=dict(ns=ns,process_peak_kib=kib or None,checksum=checksum,count=count)
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]
        rows.append(pair)
        print(json.dumps(pair))
    (work/"bench.json").write_text(json.dumps(rows,indent=2)+"\n")

def mutations(raw, tests):
    global section
    section={"commands":[]}
    # Refusals must be failed executions, never a build error. Private
    # state mutations only need the filter, ring, I/O and radix providers.
    cut=raw.index("// Offsets in the 132 KiB")
    state=bodies(providers).replace("pub fn ses_pages_", "fn ses_pages_")+Path("vendor/base/radix.lsrk").read_text()+Path("vendor/base/text.lsrk").read_text()
    state+=raw[cut:raw.index("// Positional u64 tape")]
    compact=re.sub(r"(?ms)^fn ses_archive_wire_retain.*?(?=^pub fn test_ses_archive_trace_)", "",tests)
    compact=re.sub(r"(?ms)^pub fn test_ses_archive_wire_.*?(?=^pub fn |\Z)", "",compact)
    def check_fault(item):
        i,fault=item
        old,new=fault.split("\t")
        assert old in raw[cut:],old
        if old in state:
            program=state.replace(old,new,1)+compact
        else:
            program=raw[:cut]+raw[cut:].replace(old,new,1)+tests
        reply=replay(program,work/f"fault{i}.lsrk",True)
        failures=[f["test"] for f in reply["failures"]]
        if fault in resident_faults:
            assert any(name.startswith("test_ses_archive_rust_") for name in failures), (fault,failures)
        return dict(edit=fault,failed=reply["failed"],first=failures[0],tests=failures)

    faults=Path("oracle/mutants.tsv").read_text().splitlines()
    resident_faults=Path("oracle/resident-mutants.tsv").read_text().splitlines()
    faults.extend(resident_faults)
    assert len(set(faults))==len(faults)
    with ThreadPoolExecutor(max_workers=2) as workers:
        section["rejected"]=list(workers.map(check_fault,enumerate(faults)))
    section["commands"].sort(key=lambda c:int(re.search(r"fault(\d+)",c)[1]))
    return section

def differential(raw,exe):
    global section
    vectors=run(exe)
    bulk=run(exe,"bulk")
    tests=Path("oracle/trace.lsrk").read_text()+vectors+Path("oracle/private.lsrk").read_text()+Path("oracle/pool.lsrk").read_text()
    for name,data in [("vectors",vectors),("bulk",bulk)]:
        (work/(name+".lsrk")).write_text(data)
        if mode!=["harvest"]:
            assert data==Path("oracle",name+".lsrk").read_text(), name+" oracle drift"
    if mode==["harvest"]: return
    generated=run(exe,"generated")
    stats={key:int(value) for key,value in re.findall(r"(\w+)=(\d+)",generated)}
    assert stats["valid"]+stats["invalid"]==stats["encoded"]==stats["segments"]==stats["windows"]==stats["prefixes"]>=1000000
    assert min(stats.values())>0
    section["generated"]=stats
    page_stats={k:int(v) for k,v in re.findall(r"(\w+)=(\d+)",run(exe,"pages"))}
    assert page_stats["paged_records"]>0 and page_stats["logical_addresses"]>=1000000
    section["pages"]=page_stats
    section["queries"]=check_queries(run,exe)
    answer=replay(raw+tests+bulk,work/"test.lsrk")
    section.update(tests=answer["passed"],arms=answer["arms"],pilot_fuel=answer["pilot_fuel"],
        rust_vectors=(vectors+bulk).count("pub fn test_"),vectors_sha256=hashlib.sha256((vectors+bulk).encode()).hexdigest())
    section=report["wasm32"]={}
    wasm=work/"port.wasm"
    run(laser,"build",work/"test.lsrk","--target=wasm32","--lean","--release","--wasm-ld-arg","-zstack-size=1048576","-o",wasm)
    section["stack_bytes"]=1048576
    section["passed"]=int(run("node","oracle/wasm.js",wasm))
    assert section["passed"]==answer["passed"]
    return tests

def integration():
    global section
    from integrate import install,suite,skip_controls,comparison
    import runpy
    # Share the session lead's offline package lookup with both controls.
    helper=Path("../checks/oracle/adapter/browser.py")
    report["browser"]=runpy.run_path(str(helper))["browser"](ws) if helper.is_file() else "unavailable"
    print("browser",report["browser"],flush=True)
    for stock in (True,False):
        section=report["stock" if stock else "rung3"]={}
        if not stock: install(ws,work,abi)
        suite(run,ws,work,section,stock)
    skip_controls(ws,work,section)
    report["comparison"]=comparison(report)
    print("comparison",report["comparison"],flush=True)

def main():
    global section
    raw=join()
    if mode==["replay"]:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            replay(raw+"".join(Path("oracle",name+".lsrk").read_text() for name in
                ("trace","vectors","private","pool","bulk")),Path(tmp)/"test.lsrk")
        return
    assert mode in (["all"],["compare"],["build"],["bench"],["harvest"],["differential"])
    build(raw)
    if mode==["build"]: return
    section=report["rung2"]={}
    exe=oracle()
    if mode==["bench"]: return bench(exe)
    tests=differential(raw,exe)
    if mode==["harvest"]: return
    if mode==["differential"]:
        mutations(raw,tests)
        return
    # Mutations use only the joined K and immutable vectors. Keep the
    # two replay jobs isolated from Cargo's workspace and environment.
    with ProcessPoolExecutor(max_workers=1,mp_context=multiprocessing.get_context("spawn")) as workers:
        pending=workers.submit(mutations,raw,tests)
        try:
            integration()
        finally:
            results=pending.result()
            report["rung2"]["commands"].extend(results["commands"])
            report["rung2"].update(rejected=results["rejected"],ok=True)
            Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    if not report["comparison"]["ok"]:
        sys.exit(2)
    if mode==["all"] and (not report["stock"]["ok"] or not report["rung3"]["ok"]):
        sys.exit(1)

if __name__=="__main__":
    main()
