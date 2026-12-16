import json,os,re,shutil,subprocess as sp
from pathlib import Path

adapter=Path("oracle/adapter").resolve()
work=Path(os.environ["TMPDIR"]).resolve()
tree=work/"reference"
root=Path(os.environ.get("RUST_TREE",".")).resolve()
def check_bindings(used):
    # The expected set must survive deletion of an adapter section.
    required=set(Path("oracle/required-bindings.txt").read_text().splitlines())
    if not required or required!=used:
        raise RuntimeError(f"Region bindings missing {sorted(required-used)}, unexpected {sorted(used-required)}")

def source_bindings():
    files=[*adapter.glob("*.rs"),Path(__file__),*adapter.glob("*.py")]
    return set().union(*(set(re.findall(r"regions_k::(web_\w+)\(",p.read_text())) for p in files))

def prepare():
    if not (tree/"Cargo.toml").exists():
        shutil.copytree(root,tree,dirs_exist_ok=True,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    (tree/"target").mkdir(exist_ok=True)
    for path in ["regions.rs","scalar_region.rs","literal_regions.rs","region_cold.rs","region_drafts.rs",
                 "regions/loader.rs","regions/name_guards.rs","regions/eligibility.rs"]:
        shutil.copyfile(root/"web/src"/path,tree/"web/src"/path)

def suite(label,opts,**extra):
    cmd=["cargo","test","--offline","--locked","--no-fail-fast",*opts]
    log=work/(label+".log")
    if "exact-session-web" in opts:
        directory=Path(os.environ["REGIONS_TEST_TMP"]).resolve()
        directory.mkdir(parents=True,exist_ok=True)
        extra["TMPDIR"]=str(directory)
    with log.open("w") as f:
        r=sp.run(cmd,cwd=tree,env=dict(os.environ,RUST_TEST_THREADS="1" if label=="scoped" else "2",**extra),stdout=f,stderr=sp.STDOUT)
    data=log.read_text()
    result=summarize(data," ".join(cmd),r.returncode)
    print(label,result,flush=True)
    if r.returncode: print(data[-1800:])
    return result

def summarize(data,command,code):
    # browser_fixture can embed a child libtest report inside a panic.
    # Only Cargo starts a new target. Match its initial count against
    # the last summary before the next target, including ignored cases.
    groups=re.split(r"^ +(?:Running |Doc-tests )[^\n]*$",data,flags=re.M)[1:]
    result=dict(command=command,code=code,suites=len(groups),passed=0,failed=0,ignored=0)
    failures=[]
    for group in groups:
        initial=re.search(r"^running (\d+) tests?$",group,re.M)
        reports=re.findall(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",group,re.M)
        if not initial or not reports or sum(map(int,reports[-1]))!=int(initial[1]):
            raise RuntimeError(f"Incomplete Cargo target in {command}: {group[-300:]}")
        passed,failed,ignored=map(int,reports[-1])
        result["passed"]+=passed
        result["failed"]+=failed
        result["ignored"]+=ignored
        if failed:
            # Use libtest's own list after all captured failure output.
            names=re.findall(r"^    ([^\s]+)$",group.rsplit("\nfailures:\n",1)[-1],re.M)
            if len(names)!=failed:
                raise RuntimeError(f"Missing failure names in {command}: {group[-300:]}")
            failures.extend(names)
    if failures: result["failed_tests"]=sorted(failures)
    return result

def harvest():
    prepare()
    with (tree/"web/src/regions.rs").open("a") as f:
        f.write("\n"+Path("oracle/harvest.rs").read_text())
    output=work/"regions.json"
    result=suite("harvest",["-p","exact-static-web","--lib","web_regions_harvest"],REGION_OUTPUT=str(output))
    assert not result["code"] and result["passed"]==1
    return json.loads(output.read_text())

if __name__=="__main__":
    print(len(harvest()))

def patch(file,start,end,body):
    path=tree/"web/src"/file
    s=path.read_text()
    i=s.index(start)
    j=s.index(end,i)
    path.write_text(s[:i]+body+s[j:])

def install(d):
    prepare()
    sp.run(["rustc","--edition=2021","--crate-name=regions_k","--crate-type=rlib",d/"abi/regions.rs",
            "-O","-L",d,"-lstatic=regions","-o",d/"libregions_k.rlib"],check=True)
    sections=re.split(r'^// ([\w/]+\.rs) (\w+)$',(adapter/"entries.rs").read_text(),flags=re.M)
    for file,name,body in zip(sections[1::3],sections[2::3],sections[3::3]):
        path=tree/"web/src"/file
        s=path.read_text()
        m=re.search(r'\bfn '+name+r"(?:<'a>)?\(",s)
        assert m, (name,file)
        i=s.index("{",m.end())
        j=s.index("\n}",i)
        path.write_text(s[:i+1]+"\n"+body+s[j:])
    patch("regions/loader.rs","    crate::sanitize::escape_inline_script", "\n}",(adapter/"values.rs").read_text())
    with (tree/"web/src/regions.rs").open("a") as f:
        for module in ("plan_view","file_map"):
            path=Path("../shared/adapter",module+".rs").resolve()
            f.write(f'\n#[path = "{path}"] mod {module};\n')
        f.write("\n"+(adapter/"bridge.rs").read_text())
        f.write("\n"+(adapter/"pages.rs").read_text())
    patch("regions/name_guards.rs","#[derive(Default)]","pub(super) fn direct_name_guard",(adapter/"guards.rs").read_text())
    patch("region_cold.rs","    let body = page","    Ok((\n        script,",'''
    let ids=resource::slots(&cold_plan).iter().map(|id|resource::slots(plan).binary_search(id).unwrap() as u32).collect::<Vec<_>>();
    let mut handoff=String::new();
    let mut stop=String::new();
    if !timers.is_empty() {
        handoff=crate::admission::clock::handoff(timers);
        stop.push_str(crate::admission::clock::retire(timers.iter().any(|&i|plan.timers[i].frame)));
    }
    let mut hooks=String::new();
    if let Some(h)=&page.control_hooks { hooks.push_str(h.retire()); }
    let submit=crate::control::admission::outside(&cold_plan)||handlers(&cold_plan).contains(&exact_plan::EventKind::Submit);
    let code=super::write_k(|dst|regions_k::web_region_cold_emit(page.activation.as_bytes(),handoff.as_bytes(),
        stop.as_bytes(),hooks.as_bytes(),&ids,module_url,press,submit,dst)).map_err(|_|"cold region wrapper")?;
    let script=ColdScript{code,module_url};
''')
    patch("scalar_region.rs","    let mut js = String::new();","    let mut urls", "")
    patch("scalar_region.rs","    if literal_build {\n        js.push_str", "    let finite =", (adapter/"scalar.rs").read_text())
    patch("region_drafts.rs","        let kept = ||", "        let source = press.then", (adapter/"preflight.rs").read_text())
    patch("region_drafts.rs","        if cold.is_none()","            let shell = format!",(adapter/"drafts.rs").read_text())
    patch("region_drafts.rs","            let needs_cover = joined","            cold_documents.push",'''
            let needs_cover=regions_k::web_regions_cover(joined,document.covered,dynamic_url,crate::routes::split::active(plan,census)).unwrap();
''')
    patch("region_drafts.rs","    let hrefs: BTreeSet", "    let mut samples =", "    let patterns=super::RegionPatterns::new(plan);\n    let fallback=patterns.fallback;\n")
    patch("region_drafts.rs","    let targets:", "    for (row, sample)", (adapter/"route_table.rs").read_text())
    patch("region_drafts.rs","    let mut samples =","    let mut route_names=",'''
    let matches=documents.iter().map(|(url,_)|patterns.lookup(plan,url).unwrap_or(u32::MAX)).collect::<Vec<_>>();
    let mut result=vec![0;plan.routes.len()];
    let n=regions_k::web_regions_samples(&matches,fallback.unwrap_or(u32::MAX),&mut result).unwrap();
    assert_eq!(n,result.len() as i64);
    let samples=result.into_iter().map(|v|v.checked_sub(1).map(|i|(&documents[i as usize].0,&documents[i as usize].1)));
''')
    patch("regions.rs","        let mut matches = template.match_indices", "        Ok(Self::at(start + offset",'''
        let offset=usize::try_from(regions_k::web_regions_template(template.as_bytes(),source.as_bytes()).unwrap())
            .map_err(|_|format!("Continuation template needs one {source:?} point"))?;
''')
    patch("literal_regions.rs","    let path_segment =", "        if !link && !markdown", (adapter/"literal.rs").read_text())
    patch("literal_regions.rs","table.matches_pattern(href)",".is_some()", "table.lookup(plan,href)")
    patch("literal_regions.rs",'        ("actions",','        ("nodes",',"""
        ("actions",plan.actions.iter().enumerate().all(|(i,_)|action(i,u32::MAX))),
        ("handlers",plan.handlers.iter().enumerate().all(|(i,h)|action(h.action.0 as usize,i.try_into().unwrap()))),
""")
    patch("literal_regions.rs","    let region = |r:", "    // The table is closed",'''
    let region=|r:&exact_plan::RegionsRow|regions_k::web_regions_literal_arm(router.0,r.kind as u32,
        &opcodes(r.subject),&opcodes(r.key),literal(r.key)).unwrap();
''')
    patch("literal_regions.rs","    let rows = [", '        ("derives",',(adapter/"admission.rs").read_text())
    patch("literal_regions.rs",'        ("effects",', '    ];', "")
    patch("literal_regions.rs","    let mut used =", "\n}\n\n/// A literal document",'''
    let mut events=vec![];
    for (index,(url,_)) in documents.iter().enumerate() {
        let Ok(runner)=projection::boot(exact_plan::Plan::clone(plan),url) else{return false;};
        let mut selected=Plan::new(plan);
        selected.facts.route_arms=Some(selection(plan,&runner));
        for op in super::region_walk(&selected,codes_for(&selected,false,&BTreeSet::new())) {
            events.extend([index as u32+1,op.op as u32,op.args[0] as u32]);
        }
    }
    regions_k::web_regions_literal(router.0,plan.slots.len() as u32,plan.derives.len() as u32,&events).unwrap()==1''')
    patch("regions.rs","    let mut live = vec![false;", "\n}\n\nfn written_slots", (adapter/"timers.rs").read_text())
    patch("regions/eligibility.rs","    let (why, fix) = if reads_entry_fragment","        (\n            \"A keyed stack view needs", """
    let fragment=reads_entry_fragment(plan,codes.clone());
    let stateful=!fragment && crate::routes::stateful(plan);
    let url=!fragment && !stateful && codes.iter().any(|&code|crate::url_inputs::reads(plan,code,false).is_some());
    let status=regions_k::web_regions_admit_stack(true,fragment,stateful,url).unwrap();
    let (why,fix)=if status==1 {
""")
    patch("regions/eligibility.rs","    } else if !crate::routes::stateful","        (\n            \"A keyed stack view that","    } else if status==2 {\n")
    patch("regions/eligibility.rs","    std::iter::once(None)", "\n}\n\n// A cold entry",'''
    let types=plan.derives.iter().map(|d|d.ty.0).collect::<Vec<_>>();
    regions_k::web_regions_fragment(entry as u32,fragment as u32,unique,&types,&wire(&ops)).unwrap()''')
    patch("region_cold.rs","    use crate::route_scroll::{private_paths", "\n}\n\npub(super) fn cold_entry", (adapter/"capture.rs").read_text())
    patch("region_cold.rs","        let press = press.map_or_else", "\n    }\n}",'''
        let mut map_at=[0u32];
        let bytes=super::write_k(|dst|regions_k::web_regions_install(html,
            activation.start.try_into().unwrap(),activation.end.try_into().unwrap(),
            self.code.as_bytes(),map.markup.as_bytes(),shared_url.unwrap_or_default().as_bytes(),
            press.unwrap_or_default().as_bytes(),self.module_url,shared_url.is_some(),press.is_some(),dst,&mut map_at)).unwrap();
        *html=bytes.into_bytes();
        map.attach(import_map,file,map_at[0] as usize);''')
    patch("region_cold.rs","fn new(integrity: impl serde::Serialize",", url_module: Option<&str>",
          "fn new<K:AsRef<str>,V:AsRef<str>>(integrity: impl IntoIterator<Item=(K,V)>")
    patch("region_cold.rs","        let mut imports =", "\n    }\n\n    pub(super) fn attach(",(adapter/"map.rs").read_text())
    patch("region_cold.rs","    let code = &mut script.code;", "\n}\n\nfn ancestors", (adapter/"stack.rs").read_text())
    patch("region_cold.rs","        let mut entry = String::new();", "        let entry = crate::sanitize", """
        let entry=super::region_settled(&top(runner.ok_or("Missing cold route settlement")?)?)?;
""")
    from adapter import decisions
    decisions.install(patch)
    from adapter import publication
    publication.install(patch)
    scalar=tree/"web/src/scalar_region.rs"
    code=scalar.read_text()
    assert code.count("active::access(")==5
    scalar.write_text(code.replace("active::access(","super::region_access("))
    # Keep the root, resource and derivative walks on one decoder.
    for source,count,prefix in [("scalar_region.rs",3,"super::"),("regions.rs",2,""),("regions/eligibility.rs",1,""),
                                ("region_drafts.rs",1,"super::"),("region_cold.rs",1,"super::")]:
        file=tree/"web/src"/source
        before=file.read_text()
        assert before.count("active::walk(")==count,source
        file.write_text(before.replace("active::walk(",prefix+"region_walk("))
    return dict(RUSTC_WRAPPER=str(adapter/"wrapper.py"),REGION_LIBRARY=str(d),RUSTDOCFLAGS=f"-L dependency={d} --extern regions_k={d}/libregions_k.rlib")

def broad(args,prefix=""):
    results=browser_inputs(args,prefix)
    for name in ["exact-web-routes-check","exact-static-web","exact-session-web"]:
        results[name]=suite(prefix+name,["-p",name],**args)
    return results

def stock():
    prepare()
    return dict(scoped=suite("stock-scoped",["-p","exact-static-web","--lib","regions::","--","--test-threads=1"]),**broad({},"stock-"))

def differences(stock,actual):
    # These two controls have to pass outright. The broad suites
    # compare with the unmodified checkout from this very invocation.
    errors=[]
    for key in ("scoped","adapter_observations","loading"):
        if key=="scoped" and key in stock: continue
        r=actual[key]
        if r["code"] or not r["passed"] or r["failed"]:
            errors.append(key+" failed")
    for key,base in stock.items():
        test=actual[key]
        for side,r in (("stock",base),("adapter",test)):
            if (not r["suites"] or r["code"]!=(101 if r["failed"] else 0)
                or not r["passed"]+r["failed"]
                or len(r.get("failed_tests",[]))!=r["failed"]):
                errors.append(key+" invalid "+side+" run")
        for field in ("command","code","suites","passed","failed","ignored","failed_tests"):
            if base.get(field)!=test.get(field): errors.append(key+" differs in "+field)
    return errors

def integrated(d,quick=False):
    args=install(d)
    if quick:
        return suite("scoped",["-p","exact-static-web","--lib","regions::","--","--test-threads=1"],**args)
    results={"scoped":suite("scoped",["-p","exact-static-web","--lib","regions::","--","--test-threads=1"],**args)}
    results["adapter_observations"]=compare_adapter(args)
    results.update(broad(args))
    return results

def browser_inputs(args,prefix=""):
    # Explicitly exercise both ignored entry points in addition to the
    # default suite. Never convert a failed browser launch to a pass.
    package=["-p","exact-static-web"]
    out=work/(prefix+"loading-site")
    build=json.dumps([str(tree/"web/tests/route-loading"),str(out),False,True])
    evidence=work/(prefix+"publications.json")
    return {
        "typed":suite(prefix+"typed",[*package,"--lib","regions::tests::typed_navigate","--","--ignored"],**args),
        "loading":suite(prefix+"loading",[*package,"--test","cold-entries","route_loading_publication","--","--ignored"],
                        EXACT_ROUTE_LOADING_BUILD=build,**args),
        "cold":suite(prefix+"cold",[*package,"--test","cold-entries"],EXACT_COLD_ENTRY_EVIDENCE=str(evidence),**args)
    }

def compare_adapter(args):
    """Replay the same private observations via the Rust-facing ABI."""
    module=tree/"web/src/regions.rs"
    before=module.read_text()
    output=work/"adapter-answers.json"
    try:
        module.write_text(before+"\n"+Path("oracle/harvest.rs").read_text())
        result=suite("adapter-answers",["-p","exact-static-web","--lib","web_regions_harvest"],
                     REGION_OUTPUT=str(output),**args)
    finally:
        module.write_text(before)
    if not result["code"] and result["passed"]==1:
        expected=json.loads(Path("oracle/regions.json").read_text())
        actual=json.loads(output.read_text())
        result["observations"]=len(actual)
        result["differences"]=[i for i,(x,y) in enumerate(zip(expected,actual)) if x!=y]
        if len(expected)!=len(actual) or result["differences"]:
            result["code"]=1
    return result

def runtime_seed(d):
    """A successful Rust build must still expose a fault in the K body."""
    import tempfile
    with tempfile.TemporaryDirectory(dir=work) as temp:
        mutant=Path(temp)
        for source in d.glob("*.lsrk"):
            if source.name!="replay.lsrk" and not source.name.startswith("mutant"):
                shutil.copy(source,mutant)
        code=mutant/"regions.lsrk"
        src=code.read_text()
        site="if i<as_i64(at): return -3"
        assert src.count(site)==1
        code.write_text(src.replace(site,"if marker.len>0 or i<as_i64(at): return -3"))
        sp.run([os.environ["LASER"],"build",code,"--release","--lean",
                "--static-lib",mutant/"libregions.a","--emit-abi",mutant/"abi"],check=True)
        key="seeded_region_loader_refuses_missing_and_duplicate_hooks"
        name="regions::continuation_tests::"+key
        opts=["-p","exact-static-web","--lib",key]
        try:
            failed=suite("runtime-seed",opts,**install(mutant))
        finally:
            control=suite("runtime-control",opts,**install(d))
        log=(work/"runtime-seed.log").read_text()
        assert failed["code"] and failed["failed_tests"]==[name] and "Region loader needs one" in log
        assert control["code"]==0 and control["passed"]==1
        return dict(site=site,seed="refuse every nonempty slot marker",refused=failed,control=control)
