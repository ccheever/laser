from pathlib import Path
from collections import Counter
import influence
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
    if label.endswith("-effects"):
        jobs=work/(label+".jobs")
        jobs.unlink(missing_ok=True)
        e["CORE_JOBS"]=str(jobs)
    log=work/(label+".log")
    Path(e["CORE_TRACE"]).unlink(missing_ok=True)
    with log.open("w") as f:
        r=subprocess.run(cmd,cwd=tree,env=e,stdout=f,stderr=subprocess.STDOUT)
    return summarize(label,cmd,opts,filters,r.returncode)

def summarize(label,cmd,opts,filters,status):
    text=(work/(label+".log")).read_text(errors="replace")
    results=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",text)
    if "--lib" in opts or "--ignored" in filters: results=results[-1:]
    elif "--test" in opts:
        # A child process inside compile_products prints its own summary.
        results=[m for m in results if int(m[4])==0]
    row=dict(command=" ".join(cmd),exit=status,suites=len(results))
    for i,key in enumerate(["passed","failed","ignored","measured","filtered"]):
        row[key]=sum(int(x[i]) for x in results)
    row["failures"]=sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED$",text,re.M)))
    if status:
        excerpt=text[text.rfind("---- "):] if "---- " in text else text
        row["output"]=excerpt.replace(str(work),"$WORK").replace(str(work.parent),"$TARGET")[-2400:]
    if "--ignored" in filters:
        import sdk_control
        if status: row["diagnostics"]=sdk_control.failures(text,work)
        row["cases"]=re.findall(r"^test (\S+) \.\.\. (ok|FAILED)$",text,re.M)
    trace=work/(label+".calls")
    if trace.exists(): row["calls"]=dict(sorted(Counter(trace.read_text().splitlines()).items()))
    print(label,{k:v for k,v in row.items() if k not in ("output","calls")},flush=True)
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
    pieces=[part("use super::*;","impl Own {"),
            part("const OPENS:","/// Core products with images"),
            part("const DIRECTORY:", "fn core_archive_args("),
            part("#[derive(Clone, Debug)]\npub struct CoreArchivePlan","impl CoreArchivePlan {")]
    # The test-only recipe constructor supplies fields directly. Encode
    # its fixture once in the same wire format as the other test inputs.
    fixture=pieces[2]
    a=fixture.index("    let mut selected = Selected::of")
    b=fixture.index("    let plan = selected.ios_plan",a)
    pieces[2]=fixture[:a]+"""    let selected = Selected::from_state((tier2 as u32)<<1
        | (tier2_stress_lab as u32)<<4
        | bits(&[images,worlds,gestures,ibex_carrier])<<6);
"""+fixture[b:]
    for unit in ["bridge","selection","products","archive"]:
        pieces.append((base/(unit+".rs")).read_text())
    pieces.append(original[original.index('#[cfg(test)]\n#[path = "core_product_tests.rs"]'):])
    (srcdir/"core_product.rs").write_text("\n".join(pieces))
    shutil.copyfile(base/"tier.rs",srcdir/"tier2_plan_check.rs")
    shutil.copyfile(base/"build.rs",tree/tool/"build.rs")
    for path in (src/"core_product_tests.rs",tool/"tests/compile_products.rs",tool/"tests/counted_loader.rs"):
        assert (tree/path).read_bytes()==(rust/path).read_bytes()

def instrument(name):
    # Observe successful returns in the generated binding. A call that
    # traps before the generated status check does not count.
    p=work/name
    code=p.read_text()
    active=None
    output=[]
    for line in code.splitlines(True):
        m=re.match(r"pub fn ((?:at_core_|at_build_target_|loader_|at_packages_|at_catalogue_|at_selection_)\w+)\(",line)
        if m:
            active=m[1]
            signature=line
            output.append(line)
            output.append('    if std::env::var("CORE_BYPASS").as_deref()==Ok("'+active+'") { return Err(LaserError::Fail(999)); }\n')
            continue
        if active and line.strip()=="Ok(out_ret)":
            output.append("""
    if let Some(path)=std::env::var_os("CORE_TRACE") {
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        file.write_all(b"%s\\n").unwrap();
    }
"""%active)
            output.append(influence.after(active,signature))
            active=None
        output.append(line)
    p.with_name("observed.rs").write_text("".join(output))

def observed():
    import loader
    install()
    instrument("abi/core.rs")
    instrument("loaderabi/history.rs")
    p=tree/src/"core_product.rs"
    p.write_text(p.read_text().replace("/abi/core.rs","/abi/observed.rs"))
    loader.install(tree)
    p=tree/"loader/src/lib.rs"
    p.write_text(p.read_text().replace("/loaderabi/history.rs","/loaderabi/observed.rs"))

def run_disabled(binary,filters,name):
    e={**os.environ,"CORE_BYPASS":name}
    p=subprocess.run([binary,"--test-threads=1",*filters],cwd=tree/tool,env=e,capture_output=True,text=True,timeout=90)
    out=p.stdout+p.stderr
    (work/("disable-"+name+".log")).write_text(out)
    if not p.returncode or "Fail(999)" not in out: raise ValueError(("bypass",name,out[-500:]))

def bypass(rows):
    manifest=influence.inventory()
    probes=[]
    for label,opts,filters in [
        ("edge",["--lib"],["build::core_product::tests::","selection::tests::tier2::",
                          "worker_haptic_mailbox_follows_the_selected_actions"]),
        ("copies",["--test","counted_loader"],[])]:
        result=suite(label,pkg,opts,filters)
        assert not result["exit"] and result["passed"]
        binary=influence.binary(sys.modules[__name__],label)
        refused=[]
        for name in sorted(manifest[label]):
            args=filters
            exe=binary
            stock="stock-library" if label=="edge" else "stock-counts"
            if name not in result["calls"]:
                if label=="edge":
                    assert name in rows["effects"][1]["calls"],name
                    exe=work/"reference-linked-effects"
                    args=["build::core_product::probes::core_effect_boundaries"]
                    stock="stock-effects"
                else:
                    assert name in rows["clock"][1]["calls"],name
                    exe=work/"reference-linked-clock"
                    stock="stock-clock"
            run_disabled(exe,args,name)
            influence.refuses(sys.modules[__name__],exe,args,name,stock)
            refused.append(name)
        probes.append(dict(control=result,entries=len(manifest[label]),refused=refused,
            stock_answer_refused=len(refused),corrupt_success_refused=[n for n in refused if n.startswith(("at_core_","at_build_target_"))],command="CORE_BYPASS or CORE_POISON=<entry> [CORE_REPLACE=<stock caller>] <test binary> --test-threads=1 "+" ".join(filters)))
    return probes

def standalone():
    it=sys.modules[__name__]
    stock=runs("stock")
    influence.save(it,"stock-library")
    budgets=[allocations("stock-counts")]
    influence.save(it,"stock-counts")
    clocks=[influence.clock(it,"stock")]
    effects=[boundaries("stock-effects")]
    influence.save(it,"stock-effects")
    observed()
    linked=runs("linked")
    budgets.append(allocations("linked-counts"))
    effects.append(boundaries("linked-effects"))
    influence.save(it,"linked-effects")
    clocks.append(influence.clock(it,"linked"))
    influence.save(it,"linked-clock")
    return dict(stock=stock,clock=clocks,tests=linked,effects=effects,allocations=budgets,claimed=False,excluded=skip)

def joined_cases(rows):
    import peer
    peer.install(sys.modules[__name__])
    joined=suite("peer-core",pkg,["--lib"],["build::core_product::tests::","selection::tests::tier2::"])
    probes=bypass(rows)
    rows.update(joined=joined,bypasses=probes,per_case=per_case())

def collect():
    rows=standalone()
    import sdk_control
    rows["sdk"]=sdk()
    rows["sdk_controls"]=sdk_control.compare(sys.modules[__name__],rows["sdk"])
    joined_cases(rows)
    return rows

def validate(rows):
    for a,b in zip(rows["stock"],rows["tests"],strict=True):
        assert a["suites"] and b["suites"] and a["passed"] and b["passed"]
        for k in ("exit","suites","passed","failed","ignored","filtered","failures"):
            assert a[k]==b[k],(k,a,b)
        assert not b["exit"] or b["failures"]
    core,external,lib,dep=rows["tests"]
    assert set(external["failures"])<={"caltrain_release_names_the_missing_app_source_carrier"}
    assert set(lib["failures"])<={"ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result"}
    for group,probe in zip(influence.inventory().values(),rows["bypasses"],strict=True):
        assert set(probe["refused"])==group and probe["stock_answer_refused"]==len(group)
    assert len(rows["per_case"]["calls"])==core_case_count()+rows["allocations"][1]["passed"]
    assert all(p["jobs"] and not p["exit"] for p in rows["effects"])
    assert rows["effects"][0]["jobs"]==rows["effects"][1]["jobs"]
    assert set(rows["effects"][1]["refused"])==set(boundary_entries)
    a,b=rows["allocations"]
    assert a["retained_and_copied"]==b["retained_and_copied"] and b["calls"]["loader_record"]>0
    assert not core["exit"] and core["passed"]>=20 and not dep["exit"]
    assert external["passed"]>=6 and external["calls"]["loader_record"]>0
    assert lib["calls"]["at_core_archive_recipe"]>0
    if sys.platform=="darwin": assert dep["calls"]["at_core_no_std"] and dep["calls"]["at_core_archive_recipe"]
    if sys.platform=="darwin":
        sdk_compile,sdk_tier=rows["sdk"]
        assert sdk_compile["passed"]+sdk_compile["failed"]==external["ignored"]
        assert sdk_tier["passed"]==1 and not sdk_tier["exit"]
        assert sdk_tier["calls"]["at_core_artifact"] and sdk_tier["calls"]["at_core_next"]
        assert sdk_compile["calls"]["at_core_initial"]>0
        for row in (sdk_compile,*rows["sdk_controls"]):
            for name in row["failures"]:
                keys=("exportWindowRestorationActivity","syncWindowAuthFence") if name.startswith("reference_") else ("E0308","CoreDrawing","CoreEngine")
                messages=" ".join(row["diagnostics"][name]["diagnostics"])
                assert all(k in messages for k in keys),(name,messages)
        assert sorted(n for r in rows["sdk_controls"] for n in r["failures"])==sorted(n for r in rows["sdk"] for n in r["failures"])
    joined=rows["joined"]
    assert not joined["exit"] and joined["passed"]==core["passed"]
    for key in ("at_core_tier2_check","at_core_tier2_headers","at_packages_local_views","at_packages_can_reuse",
                "at_catalogue_target","at_selection_inline_paragraphs","at_selection_image_control_hit","at_selection_tier2_text_promotions"):
        assert joined["calls"][key]>0

def sdk():
    if sys.platform!="darwin":
        return []
    import sdk_control
    with sdk_control.original(sys.modules[__name__],sdk_control.loader_paths):
        return [suite("linked-sdk",pkg,["--test","compile_products"],["--ignored"]),
            suite("linked-promotion",pkg,["--lib"],["--ignored","selection::tests::tier2::auto_promoted_tier2_builds_without_stress_lab"])]

def core_case_count():
    source=(tree/src/"core_product_tests.rs").read_text()
    return len(re.findall(r"^#\[test\]",source,re.M))

def per_case():
    # One process and one trace per successful case, so unrelated calls
    # from a sibling test cannot make a case look covered.
    result={}
    for label,file,regex in [("edge","lib","build::core_product::tests::"),("copies","counted_loader","")]:
        log=(work/(label+".log")).read_text()
        binary=re.findall(r"Running (?:unittests src/lib.rs|tests/counted_loader.rs) \(([^\n]+)\)",log)[-1]
        names=re.findall(r"^test ("+regex+r"\S+) (?:- should panic )?\.\.\. ok$",log,re.M)
        assert len(names)==(core_case_count() if label=="edge" else json.loads((work/"copies.json").read_text())["passed"]),names
        for name in names:
            trace=work/"case.calls"
            trace.unlink(missing_ok=True)
            p=subprocess.run([binary,"--exact","--test-threads=1",name],cwd=tree/tool,
                env={**os.environ,"CORE_TRACE":str(trace)},capture_output=True,text=True,timeout=90)
            assert not p.returncode and "1 passed" in p.stdout,(name,p.stdout[-400:])
            calls=Counter(trace.read_text().splitlines()) if trace.exists() else {}
            if not calls:
                assert name.endswith("standalone_tier2_promotion_refuses_origin_and_canvas_instead_of_clobbering_links"),name
            result[name]=dict(sorted(calls.items()))
    return dict(command="<test binary> --exact --test-threads=1 <name>",calls=result)

boundary_entries=("at_core_no_std","at_core_step","at_core_register_error",
                  "at_build_target_dynamic_core_archive","at_core_error")

def boundaries(label):
    p=tree/src/"core_product.rs"
    original=p.read_bytes()
    try:
        p.write_bytes(original+b"\n#[cfg(test)] mod probes {\n"+Path("oracle/effects.rs").read_bytes()+b"\n}\n"+Path("oracle/jobs.rs").read_bytes())
        test="build::core_product::probes::core_effect_boundaries"
        result=suite(label,pkg,["--lib"],[test,"build::core_product::product_boundaries"])
        assert result["passed"] and not result["exit"],result
        raw=(work/(label+".jobs")).read_bytes()
        import hashlib
        result["jobs"]=dict(events=len(raw.splitlines()),sha256=hashlib.sha256(raw).hexdigest())
        if label=="linked-effects": assert raw==(work/"stock-effects.jobs").read_bytes()
        if label=="linked-effects":
            log=(work/(label+".log")).read_text()
            binary=re.findall(r"Running unittests src/lib.rs \(([^\n]+)\)",log)[-1]
            result["refused"]=[]
            for name in boundary_entries:
                assert result["calls"][name]
                run_disabled(binary,[test],name)
                result["refused"].append(name)
        (work/(label+".json")).write_text(json.dumps(result,indent=2))
        return result
    finally:
        p.write_bytes(original)

def allocations(label):
    result=suite(label,pkg,["--test","counted_loader"],["--nocapture"])
    assert result["passed"] and not result["exit"]
    text=(work/(label+".log")).read_text()
    copies={}
    for name,n,count in re.findall(r"(plain(?: cloning)?|captured(?: cloning)?): (\d+) retained, (\d+) copied",text):
        copies.setdefault(name,[]).append([int(n),int(count)])
    assert set(copies)=={"plain","captured","plain cloning","captured cloning"}
    for name,measurements in copies.items():
        assert measurements==[[n,n if name.endswith(" cloning") else 0] for n in (8,64,512)]
    result["retained_and_copied"]=copies
    (work/(label+".json")).write_text(json.dumps(result,indent=2))
    return result
