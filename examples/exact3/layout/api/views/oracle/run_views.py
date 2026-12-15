from pathlib import Path
import json, os, platform, sys
sys.path.insert(0,str(Path("../oracle").resolve()))
import workspace
from run import run, rust, join, verify, LASER, RUST
HERE=Path(__file__).resolve().parents[1]
os.chdir(HERE)
OUT=workspace.OUT=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"layout-views"
os.environ["TMPDIR"]=str(OUT)
pin=Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else Path("../oracle/compiler-pin")
e={"rust":"fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f","compiler":pin.read_text().strip(),"host":platform.platform()}
def collect():
    work=workspace.mirror("trace")
    file=work/"layout/api/src/scroll.rs"
    file.write_text(workspace.method(file.read_text(),"computed_pair",before='''
        if let Ok(path)=std::env::var("LA_INPUT"){
            use std::io::Write;
            let row=format!("{} {}\\n",inline as u32,block as u32);
            std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(row.as_bytes()).unwrap();
        }
    '''))
    log=OUT/"pairs"
    log.write_text("")
    observed=workspace.suite(work,"exact-layout","--","--include-ignored",env={"LA_INPUT":str(log)})
    run("rustc",*rust(),HERE/"oracle/make.rs","-o",OUT/"make",cwd=RUST)
    import subprocess
    data=subprocess.check_output([OUT/"make"],input=log.read_bytes())
    Path("oracle/pairs.txt").write_bytes(data)
    return observed,len(log.read_text().splitlines()),data.decode().splitlines()

def main():
    observed,count,rows=collect()
    os.chdir(HERE.parent)
    src=join([HERE/p for p in (HERE/"SOURCES").read_text().split()])
    os.chdir(HERE)
    prod=OUT/"views.lsrk"
    prod.write_text(src)
    e["rung1"]={"command":"laser verify views.lsrk --target=native64 --lean --json",**verify(prod,"native64")}
    run(LASER,"build",prod,"--target=native64","--release","--lean","--static-lib",OUT/"libviews.a")
    e["rung1"]["build"]="laser build views.lsrk --target=native64 --release --lean --static-lib libviews.a"
    for row in rows:
        a,b,x,y,s=row.split()
        src+=f"""
fn test_la_views_{a}_{b}() -> bool:
	let pair=la_overflow_computed_pair(LaIndexPair(first: {a}, second: {b}))
	return pair.first=={x} and pair.second=={y} and la_overflow_is_scrollable({a})=={"true" if s=="1" else "false"}
"""
    tests=OUT/"replay.lsrk"
    tests.write_text(src)
    report=json.loads(run(LASER,"test",tests,"--json",capture=True))
    assert report["ok"] and report["passed"]==len(rows)
    e["replay"]={"command":"laser test replay.lsrk --json","calls":count,"suite":observed,"passed":report["passed"],"arms":report["arms"]}
    print(e)
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
main()
