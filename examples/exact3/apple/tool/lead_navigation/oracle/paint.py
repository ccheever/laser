"""Project decoded rows and substitute a logical clock at the sleep boundary."""
from stock import *
from fields import lines,src
import tempfile


def harvest():
    env=setup()
    s=lines(src/"paint_capture.rs")
    code=(here/"paint.rs").read_text().replace("// HELPERS",s(76,189)).replace("// HOLD",s(30,30))
    loop=s(39,49)+'log.push(permit.display().to_string());\n'+s(51,52)+s(59,66)+s(68,70)
    loop=loop.replace("Instant::now() >= deadline","time >= 10000")
    loop=loop.replace("sleep(Duration::from_millis(75));",'log.push("75".into());')
    folder=tree/"apple/tool/examples/nav_paint"
    folder.mkdir(parents=True,exist_ok=True)
    (folder/"main.rs").write_text(code.replace("// LOOP",loop))
    cmd=["cargo","build","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","nav_paint","--message-format=json-render-diagnostics"]
    with (work/"paint-build.log").open("w") as log:
        build=subprocess.check_output(cmd,cwd=tree,env=env,stderr=log,text=True)
    paths=[r["executable"] for r in map(json.loads,build.splitlines()) if r.get("executable") and r["target"]["name"]=="nav_paint"]
    path,=paths
    assert Path(path).is_relative_to(work)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        result=subprocess.check_output([path],cwd=tmp,env=env,text=True,stderr=subprocess.DEVNULL)
    (work/"paint.jsonl").write_text(result)
    print(len(result.splitlines()),"paint comparisons")


if __name__=="__main__":harvest()
