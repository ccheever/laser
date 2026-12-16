"""Return an empty result before a real K call, one generated binding at a time."""
import json, os, re, shutil, subprocess, tempfile
from pathlib import Path
import integrate as api

def extra(root):
    # Expose a private function to the test through its parent module.
    file=root/"region_drafts.rs"
    code=file.read_text()
    assert code.count("\nfn navigation_manifest(")==1
    code=code.replace("\nfn navigation_manifest(","\npub(super) fn navigation_manifest(")
    # Copy the exact statement from each implementation. The form
    # publication can consume a false result without changing its bytes.
    start=code.index("let needs_cover")
    statement=code[start:code.index(";",start)+1]
    def segment(first,last):
        begin=code.index(first)
        return code[begin:code.index(last,begin)]
    declarations=segment("let mut query_shells","let prelude =")
    insert=segment("query_shells.insert" if "query_shells.insert" in code else "query_shells.push","        }\n        if let Some(mut code)")
    rewrite=segment("if !query_shells.is_empty()", "if !cold_documents")
    paths=segment("let paths = if literal_build" if "let paths = if literal_build" in code else "let (store,rows)=super::string_pairs(&templates)", "let view = view_for")
    file.write_text(code+"""
#[cfg(test)]
pub(super) fn manifest_cases(plan:&Plan,literal_build:bool)->Result<(String,Vec<u8>,u32),String>{
    let templates=BTreeMap::from([("a","aa"),("b","bb")]);
    """+paths+"""
    let mut manifest_rows=0;
    let files=&mut Files::from([("routes.json".to_string(),br#"[{"pattern":"/","status":200},{"pattern":"/b","redirect":"a"},{"pattern":"/b","status":null}]"#.to_vec())]);
    """+declarations+"""
    let docs=[("/".to_owned(),"i".to_owned()),("/b".to_owned(),"j".to_owned())];
    for (url,file) in &docs {
        let shell=format!("shell/{file}");
        """+insert+"""
    }
    """+rewrite+"""
    Ok((paths,files["routes.json"].clone(),manifest_rows))
}

#[cfg(test)]
pub(super) fn cover_cases(plan:&Plan,census:&Census)->Vec<bool>{
    struct Entry {covered:bool}
    let mut answers=vec![];
    for bits in 0..8 {
        let joined=bits&1!=0;
        let document=Entry{covered:bits&2!=0};
        let dynamic_url=bits&4!=0;
        """+statement+"""
        answers.push(needs_cover);
    }
    answers
}
""")
    with (root/"regions.rs").open("a") as f:
        f.write("\n"+Path("oracle/extra.rs").read_text())

def scope_summary(run):
    return api.summarize("     Running regions scope\n"+run.stdout,"regions::",run.returncode)

def new_failures(baseline,run):
    names=re.findall(r"^    (regions::\S+)$",run.stdout.rsplit("\nfailures:\n",1)[-1],re.M)
    return sorted(set(names)-set(baseline.get("failed_tests",[]))) if run.returncode else []

def run(d):
    with tempfile.TemporaryDirectory(dir=api.work) as folder:
        tmp=Path(folder)
        (tmp/"abi").mkdir()
        shutil.copy(d/"libregions.a",tmp)
        original=(d/"abi/regions.rs").read_text()
        names=[]
        def instrument(m):
            names.append(m.group(1))
            # Index zero is a *request* for the first node. Returning
            # it forever would keep growing the pending VM traversal.
            empty="-1" if m.group(1)=="web_regions_visit_request" else "Default::default()"
            return m.group(0)+"""
    let seed=super::SKIP.load(std::sync::atomic::Ordering::Relaxed);
    if (if seed==0 {*super::EXTERNAL.get_or_init(||std::env::var("REGION_SKIP").ok().and_then(|s|s.parse().ok()).unwrap_or(0))} else {seed})==%d {
        let seen=super::HIT.swap(true,std::sync::atomic::Ordering::Relaxed);
        if seed==0 && !seen {eprintln!("skipped region binding");}
        return Ok(%s);
    }
"""%(len(names),empty)
        abi=re.sub(r"^pub fn (web_\w+)\([^\n]+\) -> Result<[^\n]+> \{",instrument,original,flags=re.M)
        assert names and len(names)==original.count('pub fn web_')
        abi+="""
pub static EXTERNAL:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
pub static SKIP:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
pub static HIT:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
"""
        (tmp/"abi/regions.rs").write_text(abi)
        api.prepare()
        root=api.tree/"web/src"
        filters=["regions::","--skip","region_bypass_probe","--skip","web_regions_extra","--skip","web_regions_value_stream",
                 "--test-threads=1","--nocapture"]
        control=api.suite("scope-stock",["-p","exact-static-web","--lib",filters[0],"--",*filters[1:]])
        assert control["suites"]==1 and control["passed"] and control["code"]==(101 if control["failed"] else 0)
        extra(root)
        stock=api.suite("extra-stock",["-p","exact-static-web","--lib","web_regions_extra"],
                        REGION_OUTPUT=str(tmp/"stock"))
        assert not stock["code"] and stock["passed"]==1
        expected=json.loads((tmp/"stock").read_text())
        args=api.install(tmp)
        extra(root)
        loader="web/src/regions/loader.rs"
        with (api.tree/loader).open("a") as f:
            f.write("\n#[cfg(test)] mod stock {\n"+(api.root/loader).read_text()+"\n}\n")
            f.write(Path("oracle/values.rs").read_text())
        used=set()
        for file in [*root.glob("*.rs"),*(root/"regions").glob("*.rs")]:
            used.update(re.findall(r"regions_k::(web_\w+)\(",file.read_text()))
        api.check_bindings(used)
        assert used.issubset(names)
        probe=(Path("oracle/harvest.rs").read_text().replace("#[test]","")+"""
#[test]
fn region_bypass_probe(){
    use std::sync::atomic::Ordering::Relaxed;
    let path=std::env::var_os("REGION_OUTPUT").unwrap();
    std::fs::write(std::env::var_os("REGION_EXE").unwrap(),std::env::current_exe().unwrap().to_str().unwrap()).unwrap();
    web_regions_harvest();
    let expected=std::fs::read(&path).unwrap();
    let actual:serde_json::Value=serde_json::from_slice(&expected).unwrap();
    let stock:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var_os("REGION_STOCK").unwrap()).unwrap()).unwrap();
    assert_eq!(actual,stock);
    let mut results=vec![];
    for i in 1..=COUNT {
        regions_k::SKIP.store(i,Relaxed);
        regions_k::HIT.store(false,Relaxed);
        std::fs::write(&path,[]).unwrap();
        let ok=std::panic::catch_unwind(web_regions_harvest).is_ok();
        let outcome=if !regions_k::HIT.load(Relaxed) {"not_reached"}
            else if !ok {"panic"}
            else if std::fs::read(&path).unwrap()!=expected {"changed"}
            else {"unchanged"};
        results.push(outcome);
    }
    std::fs::write(&path,serde_json::to_vec(&results).unwrap()).unwrap();
}
""".replace("COUNT",str(len(names))))
        output=tmp/"out.json"
        with (root/"regions.rs").open("a") as f:
            f.write("\n"+probe)
        try:
            test=api.suite("bypass",["-p","exact-static-web","--lib","region_bypass_probe"],
                           REGION_OUTPUT=str(output),REGION_EXE=str(tmp/"binary"),
                           REGION_STOCK=str(Path("oracle/regions.json").resolve()),**args)
            assert test["passed"]==1 and not test["code"]
            observations=dict(zip(names,json.loads(output.read_text())))
            assert len(observations)==len(names)
            result={name:observations[name] for name in sorted(used)}
            # Run the exact binary cargo built. Some decisions need a full
            # publication and do not occur during the private observations.
            binary=(tmp/"binary").read_text()
            def compare(seed):
                output.unlink(missing_ok=True)
                run=subprocess.run([binary,"web_regions_extra","--nocapture"],cwd=api.tree/"web",
                    env=dict(os.environ,REGION_SKIP=str(seed),REGION_OUTPUT=str(output)),
                    text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
                if seed and "skipped region binding" not in run.stdout: return "not_reached"
                if run.returncode:
                    assert seed and "regions::web_regions_extra" in run.stdout,run.stdout[-2000:]
                    return "failed_test"
                observed=json.loads(output.read_text())
                if expected!=observed:
                    assert seed,[(i,x[0]) for i,(x,y) in enumerate(zip(expected,observed)) if x!=y]
                    return "changed"
                return "unchanged"
            assert compare(0)=="unchanged"
            cmd=[binary,*filters]
            def scoped(seed):
                return subprocess.run(cmd,cwd=api.tree/"web",env=dict(os.environ,REGION_SKIP=str(seed)),
                                      text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            baseline=scoped(0)
            (api.work/"scope-adapter.log").write_text(baseline.stdout)
            observed=scope_summary(baseline)
            assert observed==dict(control,command="regions::"),(control,observed,baseline.stdout[-2500:])
            if observed["failed"]:
                print("Shared stock failures. See scope-stock.log and scope-adapter.log",observed,flush=True)
            witnesses={}
            for name in result:
                if result[name] not in ("not_reached","unchanged"): continue
                seed=names.index(name)+1
                outcome=compare(seed)
                if outcome!="not_reached": result[name]=outcome
                if outcome in ("changed","failed_test"):
                    witnesses[name]=["regions::web_regions_extra"]
                    continue
                r=scoped(seed)
                if "skipped region binding" in r.stdout:
                    failures=new_failures(observed,r)
                    result[name]="failed_test" if r.returncode and failures else "unchanged"
                    witnesses[name]=failures
            stream=api.suite("value-stream",["-p","exact-static-web","--lib","web_regions_value_stream"],
                             REGION_OUTPUT=str(tmp/"stream"),**args)
            assert not stream["code"] and stream["passed"]==1
            stream["entries"]=["quote_rows","continuation_declaration","loader","region_settled"]
            stream["compared_per_entry"]=int((tmp/"stream").read_text())
            assert stream["compared_per_entry"]>=1_000_000
            return {"command":test["command"],"stream":stream,"extra_stock":stock,"extra_matched":len(expected),
                    "scope":cmd[1:],"stock_scope":control,"adapter_scope":observed,"witnesses":witnesses,"early_return":result}
        finally:
            api.install(d)
