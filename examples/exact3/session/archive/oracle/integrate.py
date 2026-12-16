"""Install only the archive adapter in an independent scratch workspace."""
import os, re, shutil, hashlib
from pathlib import Path
from probes import replacement

def install(ws, work, abi):
    src=ws/"session/src/abandoned.rs"
    original=(Path(os.environ["RUST_TREE"])/"session/src/abandoned.rs").read_text()
    tests=original[original.index("#[cfg(test)]\nmod tests {"):]
    src.write_text(Path("oracle/adapter/store.rs").read_text()+"\n"+tests)
    assert src.read_text().endswith(tests)
    path=src.with_suffix("")
    path.mkdir(exist_ok=True)
    shutil.copyfile("oracle/adapter/values.rs",path/"values.rs")
    # Keep generated unsafe bindings outside the forbid(unsafe_code) session.
    lib=work/"archive-ffi"
    lib.mkdir(exist_ok=True)
    (lib/"Cargo.toml").write_text('[package]\nname="archive-ffi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (lib/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}", std::env::var("ARCHIVE_ABI").unwrap());println!("cargo:rustc-link-lib=static=port");}\n')
    manifest=ws/"session/Cargo.toml"
    toml=(Path(os.environ["RUST_TREE"])/"session/Cargo.toml").read_text()
    manifest.write_text(toml.replace("[dependencies]",'[dependencies]\narchive-ffi = { path = "../../archive-ffi" }'))
    lock=(Path(os.environ["RUST_TREE"])/"Cargo.lock").read_text()
    a=lock.index('[[package]]\nname = "exact-session"')
    b=lock.index("dependencies = [",a)+len("dependencies = [")
    lock=lock[:b]+'\n "archive-ffi",'+lock[b:]
    lock+='\n[[package]]\nname = "archive-ffi"\nversion = "0.1.0"\n'
    (ws/"Cargo.lock").write_text(lock)
    os.environ["ARCHIVE_ABI"]=str(abi)
    os.environ["TMPDIR"]=str(work.parent.parent)
    def hit(m):
        return ('''    if std::env::var("SES_SKIP").as_deref()==Ok("NAME") && !std::thread::panicking() {
        std::fs::write(std::env::var_os("SES_SENTINEL").unwrap(),"NAME").unwrap();
        return Err(LaserError::ContractViolation);
    }
''' +m[0]+'''
    if st==0 {
        static HIT:std::sync::Once=std::sync::Once::new();
        HIT.call_once(||if let Some(dir)=std::env::var_os("SES_HITS"){
            std::fs::write(std::path::Path::new(&dir).join("NAME"),"").unwrap();
        });
        if std::env::var("SES_REPLACE").as_deref()==Ok("NAME") && !std::thread::panicking() {
            let previous = out_ret;
            out_ret = REPLACEMENT;
            if previous != out_ret {
                std::fs::write(std::env::var_os("SES_SENTINEL").unwrap(),"NAME").unwrap();
            }
        }
    }''').replace("NAME",m[1]).replace("REPLACEMENT",replacement(m[1]))
    code,n=re.subn(r"(?m)^    let st = unsafe \{ laser_(ses_archive_\w+)\(.*$",hit,(abi/"port.rs").read_text())
    assert n>0
    # Change only the measured lengths passed to K in a separate run of
    # the existing oversized test. K must assign both paged routes.
    begin="    let st = unsafe { laser_ses_archive_route("
    assert code.count(begin)==1
    code=code.replace(begin, """    let (words,bytes)=if std::env::var_os("SES_MEASURE_PROBE").is_some() {
        (u32::MAX as u64, if bytes>1000 {1u64<<32} else {bytes})
    } else { (words,bytes) };
"""+begin)
    end="    LaserError::from_status(st)?;"
    at=code.index(end,code.index(begin))
    code=code[:at]+"""    if let Some(path)=std::env::var_os("SES_MEASURE_PROBE") {
        std::fs::write(std::path::Path::new(&path).join(out_ret.to_string()),"").unwrap();
    }
"""+code[at:]
    (lib/"lib.rs").write_text(code)

def summarize(out, code, work):
    # Captured subprocess runs have filtered tests. Count only complete
    # targets. A child failure still appears in the parent diagnostic.
    counts=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; 0 filtered out;",out,re.M)
    assert counts and "could not compile" not in out, out[-1500:]
    passed,failed,ignored=map(sum,zip(*(map(int,row) for row in counts)))
    results=dict(passed=passed,failed=failed,ignored=ignored,exit=code)
    diagnostics=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*0 filtered out;[^\n]*",out,re.S)
    stripped=re.sub(r"\nfailures:\n.*?test result: FAILED[^\n]*; 0 filtered out;[^\n]*","",out,flags=re.S)
    names=sorted(re.findall(r"^test (.*?) \.\.\. FAILED$",stripped,re.M))
    assert len(names)==failed,(len(names),failed,names)
    # Split by target first. A subprocess can print its own result for
    # the same named test, and failed test diagnostics contain child logs.
    inventory=[]
    for part in re.split(r"^ +(?:Running |Doc-tests )",out,flags=re.M)[1:]:
        target=part.splitlines()[0].split(" (")[0]
        body=part.split("\nfailures:\n",1)[0]
        cases=set(re.findall(r"^test (.*?) \.\.\. (ok|ignored|FAILED)(?:, .*|)$",body,re.M))
        inventory.extend(f"{target}\t{name}\t{status}" for name,status in sorted(cases))
    assert len(inventory)==passed+failed+ignored,(len(inventory),results)
    results["inventory_sha256"]=hashlib.sha256("\n".join(sorted(inventory)).encode()).hexdigest()
    results["archive_passed"]=sorted(re.findall(r"^test abandoned::tests::(\w+) \.\.\. ok$",stripped,re.M))
    results["failures"]=names
    if code:
        text="\n".join(diagnostics) or out[-2500:]
        for d in [str(work.parent),str(work.parent.resolve()),os.environ["TMPDIR"]]:
            text=text.replace(d,"$BUILD")
        results["output"]=text
    return results

def suite(run,ws,work,report,stock):
    phase="stock" if stock else "integrated"
    if not stock:
        # Exercise block boundaries independently of the typed projection.
        os.environ["PORT_BINDINGS"]=str(work/"abi/port.rs")
        run("rustc","--edition","2021","-O","oracle/pool.rs","-L",work/"abi","-lstatic=port","-o",work/"pool-probe")
        out=run(work/"pool-probe")
        stats={k:int(v) for k,v in re.findall(r"(\w+)=(\d+)",out)}
        assert stats["inserts"]==stats["spills"]+stats["replacements"]+stats["live"]>=1000000
        report["pool_stress"]=stats
    os.environ.update(CARGO_NET_OFFLINE="true",RUST_TEST_THREADS="2",EXACT_SESSION_TEST_PREBUILT="1",
                      TMPDIR=str(work.parent.parent))
    run("cargo","build","--offline","--locked","--bins","-p","exact-cli",cwd=ws)
    for pkg in ["exact-session","exact-session-host-engine"]:
        path=work/pkg
        if not stock:
            if path.exists(): shutil.rmtree(path)
            path.mkdir()
            os.environ["SES_HITS"]=str(path)
        code,out=run("cargo","test","--offline","--locked","--no-fail-fast","-p",pkg,cwd=ws,fail=None)
        (work/(phase+"-"+pkg+".log")).write_text(out)
        result=summarize(out,code,work)
        if not stock:
            calls=sorted(x.name for x in path.iterdir())
            result["bindings"]=calls
            assert calls, "No archive entry reached"
        print(phase,pkg,result["passed"],"passed",result["failed"],"failed",flush=True)
        report[pkg]=result
    os.environ.pop("SES_HITS",None)
    report["ok"]=all(report[p]["exit"]==0 for p in ["exact-session","exact-session-host-engine"])

def skip_controls(ws,work,report):
    import subprocess,tempfile
    output=(work/"integrated-exact-session.log").read_text()
    exe=Path(re.search(r"Running unittests src/lib.rs \(([^)]+)\)",output)[1])
    if not exe.is_absolute(): exe=ws/exe
    required=set(re.findall(r"k::(ses_archive_\w+)\(",Path("oracle/adapter/store.rs").read_text()))
    contract=set(Path("oracle/bindings.txt").read_text().split())
    assert contract and contract==required,contract.symmetric_difference(required)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        case="oversized_newer_generation_does_not_return_older_spilled_generation"
        hits=Path(tmp)/"calls"
        hits.mkdir()
        p=subprocess.run([exe,case],cwd=ws/"session",text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
            env=dict(os.environ,TMPDIR=tmp,SES_MEASURE_PROBE=tmp,SES_HITS=str(hits)),timeout=60)
        routes=sorted(int(path.name) for path in Path(tmp).iterdir() if path.name.isdigit())
        assert p.returncode==0 and "1 passed" in p.stdout and routes==[0xfffffffe,0xffffffff],(routes,p.stdout[-1000:])
        measured={x.name for x in hits.iterdir()}
        report["synthetic_sizes"]=dict(case=case,routes=routes,exit=p.returncode,bindings=sorted(measured))
    ordinary=set(report["exact-session"]["bindings"])
    overflow={"ses_archive_plan","ses_archive_page","ses_archive_compact"}
    assert required-overflow<=ordinary,required-overflow-ordinary
    assert overflow<=measured,overflow-measured
    assert required==ordinary|measured,required.symmetric_difference(ordinary|measured)
    report["masked_replacements"]={}
    for action,field in [("SES_SKIP","skip_rejected"),("SES_REPLACE","replacement_rejected")]:
        rejected={}
        for name in sorted(required):
            case="oversized_newer_generation_does_not_return_older_spilled_generation"
            if name.endswith(("_defaults","_expired_count","_disk_bytes","_ram_len","_check","_access","_window")):
                case="ram_cap_and_16mib_disk_ring_enforce_bounds_provenance_expired_and_stale_generation"
            if name.endswith(("_get_ram","_has_ram_ticket")):
                case="answer_authorization_counts_held_and_archived_lookups"
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                marker=Path(tmp)/"signal"
                env=dict(os.environ,TMPDIR=tmp,SES_SENTINEL=str(marker))
                env[action]=name
                if name in overflow:
                    env["SES_MEASURE_PROBE"]=tmp
                p=subprocess.run([exe,case],cwd=ws/"session",text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                    env=env,timeout=180)
                (work/(action+"-"+name+".log")).write_text(p.stdout)
                assert marker.is_file() and marker.read_text()==name, (action,name,p.stdout[-500:])
                leaked=bool(list(Path(tmp).glob("exact-abandoned-*")))
                row=dict(case=case,exit=p.returncode,leak=leaked,synthetic=name in overflow)
                if p.returncode!=0 or leaked:
                    rejected[name]=row
                else:
                    # A held capability can already give the same stale
                    # verdict as an archive hit. Require the exact getter
                    # comparison in both modes for this masked result.
                    assert (action,name)==("SES_REPLACE","ses_archive_get_ram"),(action,name,p.stdout[-500:])
                    assert "1 passed" in p.stdout
                    report["masked_replacements"][name]=row
        report[field]=rejected
        print(len(rejected),field,flush=True)

def compare(ctrl,tested):
    tested["only_with_k"]=sorted(set(tested["failures"])-set(ctrl["failures"]))
    tested["only_in_stock"]=sorted(set(ctrl["failures"])-set(tested["failures"]))
    keys=("exit","passed","failed","ignored","archive_passed","failures","inventory_sha256")
    return [k for k in keys if ctrl[k]!=tested[k]]

def comparison(report):
    changes={}
    for name in ("exact-session","exact-session-host-engine"):
        ctrl=report["stock"][name]
        tested=report["rung3"][name]
        changes[name]=compare(ctrl,tested)
        # Replacing one failure while preserving counts must fail too.
        extra=dict(ctrl,failures=ctrl["failures"][:-1]+["injected_failure"])
        assert "failures" in compare(ctrl,extra) and extra["only_with_k"]
        assert "inventory_sha256" in compare(ctrl,dict(ctrl,inventory_sha256="changed"))
    archive=report["rung3"]["exact-session"]
    ok=not any(changes.values()) and bool(archive["archive_passed"]) and bool(report["rung3"]["skip_rejected"])
    integrated=report["rung3"]
    masked=integrated["masked_replacements"]
    ok=ok and set(integrated["skip_rejected"])==set(integrated["replacement_rejected"])|set(masked)
    if masked:
        assert set(masked)=={"ses_archive_get_ram"}
        for route in ("ordinary","paged"):
            controls=report["rung2"]["queries"][route]["controls"]["get_ram"]
            assert controls["change"] and controls["rust"]
    return dict(ok=ok,changed=changes)
