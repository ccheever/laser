from pathlib import Path as P
import json, os, re, subprocess
from workspace import prepare
import paired


def install(work, run):
    tree = prepare(work)
    web = tree/"web"
    src = web/"src"
    run("rustc", "--edition=2021", "-O", "--crate-name", "webcss_k", "--crate-type=rlib",
        "webcss.rs", "-L", ".", "-lstatic=webcss", "-o", "libwebcss_k.rlib", cwd=work)
    path = web/"build.rs"
    path.write_text(path.read_text().replace("fn main() {",'''fn main() {
    println!("cargo:rustc-link-search={}", env!("WEB_CSS_LIB"));
    println!("cargo:rerun-if-changed={}/libwebcss_k.rlib", env!("WEB_CSS_LIB"));'''))
    path = src/"lib.rs"
    path.write_text(path.read_text().replace("motion::WASM_FIX","motion::fix()")+"\nextern crate webcss_k;\n")
    path = src/"nodes.rs"
    path.write_text(path.read_text().replace("crate::motion::DYNAMIC_STYLE_HELPER_JS","&crate::motion::helper()"))
    for name,adapter in [("css_sheet","sheet"),("motion","motion")]:
        path=src/(name+".rs")
        s=path.read_text()
        keep=s[s.index("#[cfg(test)]\nmod tests"):]
        if name=="motion":
            read=s[s.index("fn read_module("):s.index("/// Runtime helper")]
            read=read[:read.index("    let mut required")]+"    let mut required = k::web_css_motion_need(photo).unwrap();\n"+read[read.index("    for section in Parser"):]
            read=read[:read.index("                if required.get")]+"""                let kind = match export.kind {
                    ExternalKind::Func => 0,
                    ExternalKind::Memory => 2,
                    _ => 1,
                };
                required = k::web_css_motion_seen(required, kind, export.name.as_bytes()).unwrap();
            }
        }
    }
    let name = output(32, |dst| k::web_css_motion_missing(required, dst).unwrap());
    if !name.is_empty() {
"""+read[read.index("        return Err(format!("):]
            keep=read+"\n"+keep
        path.write_text(P("oracle/adapter",adapter+".rs").read_text()+"\n"+keep)
    return tree


def suite(work,tree,stage,label,package,args):
    env=dict(os.environ,WEB_CSS_LIB=str(work),CARGO_NET_OFFLINE="true",
             NODE_OPTIONS='--require="'+str(P("../oracle/tempdir.cjs").resolve())+'"')
    log=work/(label+".log")
    observed=work/(label+".observed")
    if label in ("scoped","modules"):
        observed.unlink(missing_ok=True)
        env["WEB_CSS_OBSERVED"]=str(observed)
    result=0
    batches=[args]
    if label=="web":
        cmd=["cargo","metadata","--offline","--locked","--format-version","1","--no-deps"]
        metadata=json.loads(subprocess.check_output(cmd,cwd=tree,env=env))
        unit=next(p for p in metadata["packages"] if p["name"]==package)
        targets=[t["name"] for t in unit["targets"] if t["kind"]==["test"] and t["test"]]
        batches=[["--lib"]]+[sum((["--test",t] for t in targets[i:i+3]),[]) for i in range(0,len(targets),3)]+[["--doc"]]
    with log.open("w") as f:
        for batch in batches:
            cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p",package,*batch]
            stage["commands"].append(" ".join(cmd))
            print(" ".join(cmd),flush=True)
            p=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
            result=result or p.returncode
            if p.returncode and "could not compile" in log.read_text(): break
    text=log.read_text()
    rows=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",text)
    counts=dict(zip(["passed","failed","ignored"],[sum(map(int,col)) for col in zip(*rows)]))
    stage[label]=dict(exit=result,targets=len(rows),**counts)
    if label in ("scoped","modules") and observed.exists():
        hits=set(observed.read_text().splitlines())
        cases=set(re.findall(r"(?m)^test (.+?) \.\.\. (?:ok|FAILED)$",text))
        stage[label]["observed"]=len(cases & hits)
        stage[label]["no_direct_observation"]=sorted(cases-hits)
    stage[label]["failures"]=sorted(set(re.findall(r"(?m)^test (.+?) \.\.\. FAILED$",text)))
    if result:
        keep=re.sub(r"(?m)^test .+ \.\.\. (?:ok|ignored.*)\n","",text)
        for key,path in [("WORK",work),("TARGET",env["CARGO_TARGET_DIR"]),("HOME",env["HOME"])]:
            keep=keep.replace(str(path),"$"+key)
        P("oracle",label+"-failure.txt").write_text("\n".join(x.rstrip() for x in keep.splitlines())+"\n")
    print(label,stage[label],flush=True)
    (work/"integration-progress.json").write_text(json.dumps(stage,indent=2)+"\n")
    return not result and counts.get("passed",0)>0


SCOPED=["--test","shadow","--test","omitted","--test","mode_pins"]
MODULES=["--lib","--","css_sheet::","motion::"]


def stock(work,stage):
    tree=prepare(work)
    for label,args in [("reference-scoped",SCOPED),("reference-modules",MODULES)]:
        suite(work,tree,stage,label,"exact-static-web",args)
        if label=="reference-scoped" and "release_publications_keep_every_byte" in stage[label]["failures"]:
            paired.publication(work,True)


def exercise(work,stage,run,full):
    tree=install(work,run)
    package="exact-static-web"
    scoped=suite(work,tree,stage,"scoped",package,SCOPED)
    if not scoped and "could not compile" in (work/"scoped.log").read_text():return False
    matched=True
    if "release_publications_keep_every_byte" in stage.get("reference-scoped",{}).get("failures",[]):
        matched=paired.compare(work,stage)
    units=suite(work,tree,stage,"modules",package,MODULES)
    dependent=suite(work,tree,stage,"dependent","exact-web-routes-check",[])
    if "reference-scoped" in stage:
        for key in ["scoped","modules"]:
            before=set(stage["reference-"+key]["failures"])
            after=set(stage[key]["failures"])
            stage[key]["new_failures"]=sorted(after-before)
            stage[key]["reference_only"]=sorted(before-after)
    all_web=not full or suite(work,tree,stage,"web",package,[])
    return matched and scoped and units and dependent and all_web
