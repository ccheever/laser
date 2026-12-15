"""Private persistent K sessions. The portable drivers instantiate the same owners locally."""
import os
from pathlib import Path
import re
import shutil

owners={"head":"CeDrawingHead","payload":"CeDrawPayload"}


def extras():
    return ["actions",*owners]


def stage(folder,name,tests):
    folder.mkdir(exist_ok=True,parents=True)
    file=folder/(name+".lsrk")
    if name=="actions":
        engine=Path(os.environ.get("CE_DRAW_SHARED",".."))
        shutil.copy(engine/"types.lsrk",folder)
        for dep in ["posted","shell","journal_store","hooks"]:
            shutil.copy(engine/"shared"/(dep+".lsrk"),folder)
        body=Path("actions.lsrk").read_text().replace("../shared/","")
    else:
        body=Path("retained",name+".lsrk").read_text()
        for row in re.findall(r'^from "([^"]+)" import',body,re.M):
            shutil.copy(Path("retained",row),folder)
    if tests and name=="payload":
        body+="\nowner CePayloadTight:"+body.split("owner CeDrawPayload:")[1].replace("arena_new(0)","arena_new(16)")
    if tests and name=="head":
        # A two-element budget makes failed growth observable without OOM.
        body+="\nowner CeDrawingTight:"+body.split("owner CeDrawingHead:")[1].replace("arena_new(0)","arena_new(8)")
    if tests:
        body+="\n"+Path("oracle",name+"_tests.lsrk").read_text().replace("pub fn test_ce_drawing_", "@export_abi\npub fn test_ce_drawing_")
    file.write_text(body)
    return file


def build(work,abi,run,laser):
    result={}
    for name in extras():
        path=stage(work/("owner_"+name),name,False)
        flags=["--target=native64"] if name=="actions" else ["--owner",owners[name]]
        cmd=[laser,"build",path,"--release","--lean",*flags,"--emit-abi",abi,"--static-lib",abi/("lib"+name+".a")]
        out=run(cmd)
        driver=stage(work/("portable_"+name),name,True)
        tested=run([laser,"test",driver])
        passed=tested
        wasm=driver.with_suffix(".wasm")
        run([laser,"build",driver,"--lean","--release","--target=wasm32","-o",wasm])
        count=int(run(["node","oracle/wasm.js",wasm]))
        assert count==passed and count>0
        result[name]=dict(command="laser build "+path.name+" --release --lean "+" ".join(flags),
                          tests="laser test "+driver.name,passed=passed,wasm=count)
        print(name,passed,count,flush=True)
    return result
