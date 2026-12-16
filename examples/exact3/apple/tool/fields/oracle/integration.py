"""Compile unmodified assertions in a disposable workspace."""
from pathlib import Path
import os, platform, re, json, shutil, subprocess
from check import rust, work, here, results as reports

tree=work/"overlay"
tool=tree/"apple/tool"
target=work/"linked"
skip="terminating_an_exited_process_is_done_and_a_refused_signal_is_not"
def prepare():
    if not (tree/"Cargo.toml").exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        subprocess.run(["git","init","-q"],cwd=tree,check=True)
    for path in ["src/selection.rs","src/lib.rs"]:
        shutil.copyfile(rust/"apple/tool"/path,tool/path)
    for path in ["tests/fields_bridge.rs","tests/fields_entries.inc","build.rs","src/at_fields.rs","src/selection/at_views.rs"]:
        (tool/path).unlink(missing_ok=True)

def failure(log):
    lines=log.splitlines()
    key=[i for i,line in enumerate(lines) if "panicked at " in line or "Precondition failed:" in line]
    snippets=["\n".join(lines[i:i+2]) for i in key if "panicked at " in lines[i]]
    message="\n".join(snippets) or log[-1600:]
    return re.sub(r" \(\d+\) panicked at ", " panicked at ", message.replace(str(work),"$TMPDIR").replace(str(rust),"$RUST_TREE"))

def suite(label, name, package, args, filters=(), fault=None):
    cmd=["cargo","test","--offline","--locked","-p",package,*args,"--","--test-threads=1",*filters]
    env=dict(os.environ,CARGO_TARGET_DIR=str(target),TMPDIR=str(Path(os.environ["CARGO_TARGET_DIR"]).parent),
             CARGO_PROFILE_TEST_DEBUG="0",CARGO_PROFILE_DEV_DEBUG="0")
    trace=work/(label+"-"+name+".trace")
    trace.unlink(missing_ok=True)
    for variable in ("FIELDS_FAULT","FIELDS_LIB","FIELDS_TRACE"):
        env.pop(variable,None)
    if fault: env["FIELDS_FAULT"]=fault
    if label!="stock":
        env.update(FIELDS_LIB=str(work/"adapter"),FIELDS_TRACE=str(trace))
    path=work/(label+"-"+name+".log")
    with path.open("w") as out:
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    log=path.read_text()
    summaries=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; .*?; (\d+) filtered out",log,re.M)
    if "--lib" in args: summaries=summaries[-1:]
    if not summaries: raise RuntimeError(log[-2000:])
    result=dict(command=" ".join(cmd),exit=p.returncode,suites=len(summaries),
                failures=re.findall(r"^test (\S+) \.\.\. FAILED$",log,re.M))
    for i,key in enumerate(["passed","failed","ignored","filtered"]):
        result[key]=sum(int(row[i]) for row in summaries)
    if p.returncode: result["output"]=failure(log)
    if trace.exists():
        from collections import Counter
        result["calls"]=dict(Counter(trace.read_text().splitlines()))
    print(label,name,result,flush=True)
    return result

def run(label):
    prepare()
    if label=="linked":
        from adapter import install
        install(tool,work/"adapter")
    results={}
    results["targets"]=suite(label,"targets","exact-apple-tool",["--test","fields","--test","simulator","--test","slider","--test","ios_keyboard_resize"])
    results["lib"]=suite(label,"lib","exact-apple-tool",["--lib"],["--skip",skip])
    if platform.system()=="Darwin":
        results["dependent"]=suite(label,"mac","exact-macos",["--no-fail-fast"])
    (work/(label+".json")).write_text(json.dumps(results,indent=2))
    return results

def bypasses():
    from adapter import install,entries,probe
    tested={}
    changed={}
    for omit in [None,*entries()]:
        prepare()
        install(tool,work/"adapter",omit)
        probe(tool)
        observed=suite("probe",omit or "positive","exact-apple-tool",["--test","fields_bridge"])
        called=set(observed.get("calls",{}))
        assert called==set(entries())-{omit},observed
        if omit:
            assert observed["failed"]==1 and "missing K call to "+omit in observed["output"],observed
        else:
            assert not observed["exit"] and observed["passed"]==1,observed
            for name in entries():
                bad=suite("challenge",name,"exact-apple-tool",["--test","fields_bridge"],fault=name)
                assert bad["failed"]==1 and "unexpected "+name+" answer" in bad["output"],bad
                assert name in bad["calls"]
                changed[name]=bad
        tested[omit or "positive"]=observed
    return tested,changed

def adapter_archive():
    from providers import providers
    from check import build,join
    a=work/"adapter"
    a.mkdir(exist_ok=True)
    source=providers(work)+join()
    (a/"fields.lsrk").write_text(source)
    lean=build("adapter/fields.lsrk",["--static-lib","adapter/libfields.a","--emit-abi","adapter/abi"])
    return lean

def retry():
    from adapter import install
    attempts={}
    for label in ("stock","linked"):
        prepare()
        if label=="linked": install(tool,work/"adapter")
        attempts[label]=suite(label,"retry","exact-macos",["--test","navigation_insets"],
                        ["--exact","appkit_navigation_scroll_keeps_native_range_and_indicator_clearance"])
    return attempts

def identity():
    import hashlib
    from providers import providers
    from check import join
    from adapter import views
    def sha(s): return hashlib.sha256(s.encode()).hexdigest()
    sources=sorted(Path("oracle/adapter").glob("*.*"))
    return dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                host=platform.platform(),library=sha(providers(work)+join()),
                adapter=sha(views()+"".join(p.read_text() for p in sources)))

def summarize(result, reruns=None):
    from adapter import entries
    stock,linked=result["stock"],result["linked"]
    result["identity"]=identity()
    result["parity"]=all(all(s[k]==linked[name][k] for k in ("exit","passed","ignored","failed","filtered","failures"))
                         for name,s in stock.items())
    if "dependent" in stock and not result["parity"]:
        result["isolated"]=reruns or retry()
    for label in ("stock","linked"):
        for name,record in result[label].items():
            if record["exit"]:
                log=work/(label+"-"+("mac" if name=="dependent" else name)+".log")
                record["output"]=failure(log.read_text())
    expected=set(entries())
    assert set(result["bypass"])==expected|{"positive"}
    for name,probe in result["bypass"].items():
        assert bool(probe["exit"])==(name!="positive")
        missing=expected-set(probe["calls"])
        assert missing==({name} if name!="positive" else set())
        probe["trace_accepted"]=not missing
    result["bypasses_refused"]=sum(not r["trace_accepted"] for r in result["bypass"].values())
    result["new_failures"]={n:sorted(set(l["failures"])-set(stock[n]["failures"])) for n,l in linked.items()}
    result["wrong_answers_refused"]=sum(r["failed"]==1 for r in result["challenges"].values())
    if "dependent" not in linked:
        result["skipped"]=["exact-macos requires macOS and Xcode"]
    (reports/"integration.json").write_text(json.dumps(result,indent=2)+"\n")
    validate(result)
    return result

def validate(result):
    from adapter import entries
    assert result["identity"]==identity(), "rerun ./check.sh integrate"
    assert result["bypasses_refused"]==result["wrong_answers_refused"]==len(entries())
    assert set(result["challenges"])==set(entries())
    for name in entries():
        assert "unexpected "+name+" answer" in result["challenges"][name]["output"]
        assert "missing K call to "+name in result["bypass"][name]["output"]
    assert set(result["linked"]["targets"]["calls"])>={"native","native_hints"}
    for name,s in result["stock"].items():
        l=result["linked"][name]
        for record in (s,l):
            assert record["failed"]==len(record["failures"]) and bool(record["exit"])==bool(record["failed"])
        assert s["passed"]+s["failed"]==l["passed"]+l["failed"]
        assert (s["filtered"],s["ignored"])==(l["filtered"],l["ignored"])
        if l["failures"]!=s["failures"]:
            assert name=="dependent" and not l["failures"] and s["failures"]==["appkit_navigation_scroll_keeps_native_range_and_indicator_clearance"]
            assert all(not v["exit"] and v["passed"]==1 for v in result["isolated"].values())
    if "dependent" in result["linked"]:
        assert set(result["linked"]["dependent"]["calls"])==set(entries())

def combined(stock=None):
    if stock is None: stock=run("stock")
    lean=adapter_archive()
    linked=run("linked")
    result=dict(claimed=False,compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                library=lean,stock=stock,linked=linked,excluded=skip,command="./check.sh integrate")
    result["bypass"],result["challenges"]=bypasses()
    return summarize(result)

def live_bridge():
    """Run the return-value and trace controls even with a saved Cargo report."""
    from adapter import views,entries,probe
    from check import libs,run
    root=work/"live"
    src=root/"src"
    src.mkdir(parents=True,exist_ok=True)
    (root/"tests").mkdir(exist_ok=True)
    shutil.copyfile(work/"abi/fields.rs",src/"at_fields.rs")
    probe(root)
    (src/"at_views.rs").write_text(views())
    driver=(root/"tests/fields_bridge.rs").read_text().replace("#[test]","").replace(
        "fn check_field_bridge()","fn main()").replace(
        "use exact_apple_tool::selection::{native_hints, native, literal_string};","")
    shutil.copyfile(root/"tests/fields_entries.inc",src/"fields_entries.inc")
    shared="mod at_fields; use exact_schema::{PropId,NodeType};\n"
    shared+=Path("oracle/adapter/trace.rs").read_text()
    shared+=(work/"private.inc").read_text().split("fn slider(")[0]
    names=entries()
    deps=libs(tuple("exact_apple_tool exact_schema exact_core_plan exact_core_link exact_plan contract".split()))
    rejected=[]
    altered=[]
    def execute(omit,fault):
        trace=root/"live.trace"
        trace.unlink(missing_ok=True)
        env=dict(os.environ,FIELDS_TRACE=str(trace))
        env.pop("FIELDS_FAULT",None)
        if fault: env["FIELDS_FAULT"]=fault
        p=subprocess.run([root/"probe"],cwd=root,capture_output=True,text=True,env=env)
        if omit or fault:
            want="missing K call to "+omit if omit else "unexpected "+fault+" answer"
            assert p.returncode!=0 and want in p.stderr,(want,p.stderr)
        else:
            assert p.returncode==0,p.stderr
            assert set(trace.read_text().splitlines())==set(names)
    for omit in [None,*names]:
        selection="\n".join(body if name!=omit else f"use exact_apple_tool::selection::{name};"
                            for name,body in names.items())
        (src/"live.rs").write_text(shared+selection+"\n"+driver)
        run(["rustc","--edition=2021",src/"live.rs","-L","native=.","-l","static=fields",
             "-o",root/"probe",*deps])
        execute(omit,None)
        if omit: rejected.append(omit)
        else:
            for name in names:
                execute(None,name)
                altered.append(name)
    return dict(command="./check.sh bridge",entries=list(names),bypasses_refused=rejected,wrong_answers_refused=altered)
