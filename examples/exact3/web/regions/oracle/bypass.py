"""Return zero before a real K call, one generated binding at a time."""
import json, re, shutil, tempfile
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
            return m.group(0)+"""
    if super::SKIP.load(std::sync::atomic::Ordering::Relaxed)==%d {
        super::HIT.store(true,std::sync::atomic::Ordering::Relaxed);
        return Ok(Default::default());
    }
"""%len(names)
        abi=re.sub(r"^pub fn (web_\w+)\([^\n]+\) -> Result<[^\n]+> \{",instrument,original,flags=re.M)
        assert names and len(names)==original.count('pub fn web_')
        abi+="""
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
                           REGION_OUTPUT=str(output),**args)
            assert test["passed"]==1 and not test["code"]
            observations=dict(zip(names,json.loads(output.read_text())))
            assert len(observations)==len(names)
            result={name:observations[name] for name in sorted(used)}
            return {"command":test["command"],"early_return":result}
        finally:
            api.install(d)
