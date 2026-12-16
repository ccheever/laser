from pathlib import Path as P
import json, os, re, subprocess
from workspace import prepare
import paired, gesture
from results import summarize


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
    for name in ("plan_view.rs","file_map.rs"):
        (src/name).write_bytes(P("../shared/adapter",name).read_bytes())
    path = src/"lib.rs"
    path.write_text(path.read_text().replace("motion::WASM_FIX","motion::fix()")+"\nextern crate webcss_k;\nmod plan_view;\nmod file_map;\n")
    path = src/"nodes.rs"
    path.write_text(path.read_text().replace("crate::motion::DYNAMIC_STYLE_HELPER_JS","&crate::motion::helper()"))
    for name,adapter in [("css_sheet","sheet"),("motion","motion")]:
        path=src/(name+".rs")
        s=path.read_text()
        keep=s[s.index("#[cfg(test)]\nmod tests"):]
        if name=="motion":
            read=s[s.index("fn read_module("):s.index("/// Runtime helper")]
            read=read[:read.index("    let mut required")]+"    let mut required = need(photo);\n"+read[read.index("    for section in Parser"):]
            read=read[:read.index("                if required.get")]+"""                let kind = match export.kind {
                    ExternalKind::Func => 0,
                    ExternalKind::Memory => 2,
                    _ => 1,
                };
                required = seen(required, kind, export.name.as_bytes());
            }
        }
    }
    let name = missing(required);
    if !name.is_empty() {
"""+read[read.index("        return Err(format!("):]
            keep=read+"\n"+keep
        module=gesture.adapter() if name=="motion" else P("oracle/adapter",adapter+".rs").read_text()
        path.write_text(module+"\n"+keep)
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
    if label in ("web","reference-web"):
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
    counts=summarize(text)
    stage[label]=dict(exit=result,**counts)
    if label in ("scoped","modules"):
        hits=set(observed.read_text().splitlines()) if observed.is_file() else set()
        cases=set(re.findall(r"(?m)^test (.+?) \.\.\. (?:ok|FAILED)$",text))
        stage[label]["observed"]=len(cases & hits)
        stage[label]["no_direct_observation"]=sorted(cases-hits)
    if result:
        keep=re.sub(r"(?m)^test .+ \.\.\. (?:ok|ignored.*)\n","",text)
        for key,path in [("WORK",work),("TARGET",env["CARGO_TARGET_DIR"]),("HOME",env["HOME"])]:
            keep=keep.replace(str(path),"$"+key)
        P("oracle",label+"-failure.txt").write_text("\n".join(x.rstrip() for x in keep.splitlines())+"\n")
    print(label,stage[label],flush=True)
    (work/"integration-progress.json").write_text(json.dumps(stage,indent=2)+"\n")
    # A missing or truncated run cannot be equal to a failing control.
    valid=(counts["passed"]>0 and counts["failed"]==len(counts["failures"])
           and bool(result)==bool(counts["failed"]) and "could not compile" not in text
           and "process didn't exit successfully" not in text)
    if label.startswith("reference-"):
        return valid
    reference=stage["reference-"+label]
    row=stage[label]
    before=set(reference["failures"])
    after=set(row["failures"])
    row["new_failures"]=sorted(after-before)
    row["reference_only"]=sorted(before-after)
    same=all(row[k]==reference[k] for k in ("targets","passed","failed","ignored","failures","exit"))
    if label in ("scoped","modules"):
        valid=valid and row["observed"]>0 and not row["no_direct_observation"] and row["observed"]==row["passed"]+row["failed"]
    return valid and same


SCOPED=["--test","shadow","--test","omitted","--test","mode_pins"]
MODULES=["--lib","--","css_sheet::","motion::"]


def stock(work,stage):
    tree=prepare(work)
    ok=True
    for label,args in [("reference-scoped",SCOPED),("reference-modules",MODULES)]:
        ok=suite(work,tree,stage,label,"exact-static-web",args) and ok
        if label=="reference-scoped" and "release_publications_keep_every_byte" in stage[label]["failures"]:
            ok=paired.publication(work,True) and ok
    return ok


def exercise(work,stage,run,full):
    tree=install(work,run)
    package="exact-static-web"
    scoped=suite(work,tree,stage,"scoped",package,SCOPED)
    if not scoped and "could not compile" in (work/"scoped.log").read_text():return False
    matched=True
    if "release_publications_keep_every_byte" in stage.get("reference-scoped",{}).get("failures",[]):
        matched=paired.compare(work,stage)
    units=suite(work,tree,stage,"modules",package,MODULES)
    # Do not run the entire workspace twice after a failed prerequisite.
    if not (matched and scoped and units):
        stage["stopped"]="scoped/module comparison or direct observations"
        return False
    controls=prepare(work)
    if not suite(work,controls,stage,"reference-dependent","exact-web-routes-check",[]): return False
    if full and not suite(work,controls,stage,"reference-web",package,[]): return False
    tree=install(work,run)
    if not suite(work,tree,stage,"dependent","exact-web-routes-check",[]): return False
    return not full or suite(work,tree,stage,"web",package,[])
