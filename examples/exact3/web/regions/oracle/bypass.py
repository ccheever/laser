"""Return an empty result before a real K call, one generated binding at a time."""
import json, os, re, shutil, subprocess, tempfile
from pathlib import Path
import integrate as api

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
        args=api.install(tmp)
        root=api.tree/"web/src"
        used=set()
        for file in [*root.glob("*.rs"),*(root/"regions").glob("*.rs")]:
            used.update(re.findall(r"regions_k::(web_\w+)\(",file.read_text()))
        assert used and used.issubset(names)
        probe=(Path("oracle/harvest.rs").read_text().replace("#[test]","")+"""
#[test]
fn region_bypass_probe(){
    use std::sync::atomic::Ordering::Relaxed;
    let path=std::env::var_os("REGION_OUTPUT").unwrap();
    std::fs::write(std::env::var_os("REGION_EXE").unwrap(),std::env::current_exe().unwrap().to_str().unwrap()).unwrap();
    web_regions_harvest();
    let expected=std::fs::read(&path).unwrap();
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
                           REGION_OUTPUT=str(output),REGION_EXE=str(tmp/"binary"),**args)
            assert test["passed"]==1 and not test["code"]
            observations=dict(zip(names,json.loads(output.read_text())))
            assert len(observations)==len(names)
            result={name:observations[name] for name in sorted(used)}
            # Run the exact binary cargo built. Some decisions need a full
            # publication and do not occur during the private observations.
            binary=(tmp/"binary").read_text()
            cmd=[binary,"regions::","--skip","region_bypass_probe","--test-threads=2","--nocapture"]
            def scoped(seed):
                return subprocess.run(cmd,cwd=api.tree/"web",env=dict(os.environ,REGION_SKIP=str(seed)),
                                      text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            baseline=scoped(0)
            assert not baseline.returncode and "test result: ok." in baseline.stdout,baseline.stdout[-1500:]
            witnesses={}
            for name in result:
                if result[name] not in ("not_reached","unchanged"): continue
                r=scoped(names.index(name)+1)
                if "skipped region binding" in r.stdout:
                    failures=re.findall(r"^    (regions::\S+)$",r.stdout,re.M)
                    result[name]="failed_test" if r.returncode and failures else "unchanged"
                    witnesses[name]=failures
            return {"command":test["command"],"scope":cmd[1:],"witnesses":witnesses,"early_return":result}
        finally:
            api.install(d)
