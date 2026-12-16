"""Build the standalone admission owner with the lead's sibling modules."""
import hashlib, json, os, re, shutil
from pathlib import Path

def sha(data):
    return hashlib.sha256(data).hexdigest()

def stage(g,files,providers):
    imports=[]
    units=[]
    for path in files:
        body=[]
        for line in Path(path).read_text().splitlines(True):
            if line.startswith("from "):
                imports.append(line)
            else:
                body.append(line)
        units.append("".join(body))
    for line in imports:
        name=line.split('"')[1]
        shutil.copyfile((Path("..") if name=="shared.lsrk" else Path("../shared"))/name,g.S/name)
    source="".join(imports)+providers+"\n"+"\n".join(units)
    (g.S/"unit.lsrk").write_text(source)
    return "".join(imports),source

def build(g,source):
    s=g.S
    out=g.run([g.laser,"build",s/"unit.lsrk","--release","--lean","--emit-abi",s/"abi","--static-lib",s/"libunit.a"],"lean")
    yes,total=map(int,re.search(r"LEAN (\d+)/(\d+)",out).groups())
    code=(s/"abi/unit.rs").read_text()
    entries=[]
    def inject(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    code=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",inject,code)
    assert len(entries)==source.count("@export_abi") and entries
    # Change the ABI return after K ran. A Rust fallback hides the challenge.
    assert code.count("Ok(out_ret)")==len(entries)
    code=code.replace("Ok(out_ret)",'Ok(out_ret ^ if std::env::var_os("GV_CHALLENGE").is_some(){0xa58003f1}else{0})')
    (s/"bridge.rs").write_text(code)
    g.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",s/"bridge.rs","-L",f"native={s}","-lstatic=unit","-o",s/"libbridge.rlib"],"bridge")
    return dict(approved=yes,total=total,residual=total-yes,sha256=sha(source.encode())),entries

def comparator(path):
    code=Path("../oracle/compare.in").read_text()
    start='let code = bridge::$call(&mut actual).unwrap();'
    assert code.count(start)==1
    code=code.replace(start,start+'''
        let code=if std::env::var("GV_REPLACE").as_deref()==Ok(stringify!($call)){
            actual=expected.clone();
            status
        }else{code};
        let code=if std::env::var_os("GV_CHALLENGE").is_some(){code^0xa58003f1}else{code};
''')
    path.write_text(code)

def controls(g,entries):
    s=g.S
    exe=next(x["executable"] for x in map(json.loads,
        [line for line in (s/"cargo.log").read_text().splitlines() if line.startswith("{")]) if x.get("executable") and x["target"]["name"]=="gv_wide")
    calls=(s/"called").read_text().splitlines()
    vectors=(s/"vectors").read_text().splitlines()
    assert len(calls)==len(vectors)
    first={json.loads(v)[0]:case for v,case in zip(vectors,calls)}
    g.run([exe,"--test-threads=1"],"challenge",env={"GV_CHALLENGE":"1"})
    for name in entries:
        out=g.run([exe,"--exact",first[name]],"replace-"+name,(101,),
                  {"GV_CHALLENGE":"1","GV_REPLACE":name})
        assert "differential "+name in out and " ... FAILED" in out
    return entries

def generated(g,count):
    s=g.S
    pre=(g.rust/"gpu/vulkan/src/preflight.rs").read_text()
    original=pre.split("SetViewport(v) => {",1)[1].split("\n            }",1)[0]
    unit=s/"generated.rs"
    unit.write_text(Path("oracle/adapter/scan.in").read_text()+Path("oracle/generated.in").read_text().replace("/* original viewport body */",original))
    libs=[json.loads(line) for line in (s/"cargo.log").read_text().splitlines() if line.startswith("{")]
    paths=[Path(p) for x in libs for p in x.get("filenames",[]) if p.endswith(".rlib")]
    args=["rustc","--edition=2024","-O",unit,"--extern",f"bridge={s}/libbridge.rlib","-o",s/"generated"]
    for package in ("exact_gpu_device","exact_gpu_manifest"):
        lib=next(p for p in paths if p.name.startswith("lib"+package+"-"))
        args+=["--extern",f"{package}={lib}"]
    for path in sorted({p.parent for p in paths}): args+=["-L",f"dependency={path}"]
    g.run(args,"generated-build")
    out=g.run([s/"generated",str(count)],"generated")
    report={}
    for line in out.splitlines():
        name,n,miss=line.split()
        assert int(n)==count and 0<int(miss)<count
        report[name]=dict(inputs=int(n),negative=int(miss))
    assert set(report)=={"registry","shader","viewport","scan"}
    exe=next(x["executable"] for x in libs if x.get("executable") and x["target"]["name"]=="gv_wide")
    for key,seed in [("names",0x5ca11e5),("names_second",0x1badb002)]:
        out=g.run([exe,"--ignored","--exact","preflight::generated_names","--nocapture"],key,
                  env={"GV_NAMES":str(count),"GV_SEED":str(seed)})
        n,miss=map(int,re.search(r"names (\d+) (\d+)",out).groups())
        assert n==count and 0<miss<count
        report[key]=dict(seed=seed,inputs=n,negative=miss)
    return report
