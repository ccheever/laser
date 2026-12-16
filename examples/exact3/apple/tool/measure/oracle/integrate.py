"""Scratch-only workspace, unmodified libtest sources and dependent."""
from pathlib import Path
import os, re, shutil, subprocess, json, sys

def workspace(work,tree):
    dst=work/"exact3"
    if dst.exists():
        if not (work/"measure-copy").exists(): raise RuntimeError("foreign workspace")
        shutil.rmtree(dst)
    (work/"measure-copy").touch()
    def skip(directory,names):
        if Path(directory)==tree:
            return {".git","target"} | {x for x in names if work.is_relative_to(tree/x)}
        return set()
    shutil.copytree(tree,dst,symlinks=True,ignore=skip)
    subprocess.run(["git","init","-q"],cwd=dst,check=True)
    return dst

def isolated(work):
    env=os.environ.copy()
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    home=work/"home"
    home.mkdir(exist_ok=True)
    tmp=work/"tmp"
    tmp.mkdir(exist_ok=True)
    env.update(HOME=str(home),MEASURE_WORK=str(work),TMPDIR=str(tmp),
               CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    env["CARGO_TARGET_DIR"]=str(work/"integration-target")
    return env

def suite(work,root,package,name,opts,tests):
    cmd=["cargo","test","--offline","--locked","-p",package,*opts,"--","--test-threads=1",*tests]
    path=work/(name+".log")
    with path.open("w") as out:
        proc=subprocess.run(cmd,cwd=root,env=isolated(work),stdout=out,stderr=subprocess.STDOUT)
    log=path.read_text(errors="replace")
    rows=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",log)
    if "--lib" in opts: rows=rows[-1:]
    result=dict(command=" ".join(cmd),exit=proc.returncode)
    for i,k in enumerate(["passed","failed","ignored","measured","filtered"]):
        result[k]=sum(int(r[i]) for r in rows)
    if not rows or proc.returncode:
        result["output"]=log[log.rfind("\nfailures:\n\n---- ") if "\nfailures:\n\n---- " in log else -2400:].strip().replace(str(work),"$WORK")
        result["output"]=re.sub(r"\(\d+\) panicked","panicked",result["output"])
        if not rows and proc.returncode==0: raise RuntimeError("missing libtest result")
    print(name,result,flush=True)
    return result

def suites(work,root,tag):
    omit=["--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"]
    answer={}
    for target,opts,filters in [("lib",["--lib"],omit),("launch",["--test","launch"],[]),("ratchets",["--test","ratchets"],[])]:
        answer[target]=suite(work,root,"exact-apple-tool",tag+target,opts,filters)
    if sys.platform=="darwin":
        answer["dependent"]=suite(work,root,"exact-macos",tag+"dependent",["--no-fail-fast"],[])
    else:
        answer["dependent"]=suite(work,root,"exact-session-ios",tag+"dependent",["--lib"],[])
    (work/(tag+".json")).write_text(json.dumps(answer,indent=2))
    return answer

def replace_between(s,start,end,body):
    i=s.index(start)
    j=s.index(end,i+len(start))
    return s[:i]+body+s[j:]

def adapted(path):
    text=path.read_text()
    names={"ratchets.rs":["ratchets.rs","limits.rs"],"ledger.rs":["symbols.rs"]}.get(path.name,[path.name])
    files=[(Path("oracle/adapter")/name).read_text().split("// -- ") for name in names]
    header="\n".join(f[0] for f in files)
    parts=[part for f in files for part in f[1:]]
    for part in parts:
        sig,body=part.split("\n",1)
        i=text.index("{",text.index(sig))
        indent=re.match(r" *",text[text.rfind("\n",0,text.index(sig))+1:])[0]
        j=text.index("\n"+indent+"}",i)
        text=text[:i+1]+"\n"+body+text[j:]
    return text+"\n"+header

def install(work,root):
    tool=root/"apple/tool"
    src=tool/"src"
    shutil.copy("oracle/adapter/build.rs",tool)
    with (src/"lib.rs").open("a") as f:
        f.write('\n#[allow(unused)] mod measure_ffi {include!(concat!(env!("MEASURE_WORK"),"/abi/measure.rs"));}\n')
    path=src/"launch.rs"
    s=adapted(path)
    s=replace_between(s,"        let words = &template","        match self {",'''        let arg=|i:usize|args.get(i).map(|s|s.as_bytes()).unwrap_or_default();
        match k::at_measure_run(self as u32,args.len() as u64,arg(0),arg(1),arg(2),arg(3),arg(4)).unwrap(){
            1=>return usage(ids::CLI_MISSING_ARGUMENT),
            2=>return usage(ids::CLI_UNEXPECTED_ARGUMENT),
            3=>return Err(Failure::usage(ids::CLI_UNEXPECTED_ARGUMENT,"the two products are two bundle identifiers; name the core's, then the core-seed's")),
            0=>(),_=>unreachable!()
        }
''')
    s=replace_between(s,"    if core == seed","        return Err(Failure::usage(", """    if k::at_measure_run(1,5,b"launch",b"device",b"core",core.as_bytes(),seed.as_bytes()).unwrap()!=0 {
""")
    s=replace_between(s,"        let mut marks = Vec::new();","\n    }\n}",Path("oracle/adapter/stream.rs").read_text())
    s=replace_between(s,"    let bundle = |at: &Path|","    Ok(to)", """
    for path in to.ancestors(){
        let ext=path.extension().unwrap_or_default().as_encoded_bytes();
        if k::at_measure_destination(true,ext,path.join("Info.plist").exists(),false,false).unwrap()==2{
            return refuse("is inside an application bundle")
        }
    }
    let exists=to.exists();
    let empty=exists && fs::read_dir(&to).is_ok_and(|mut held|held.next().is_none());
    if k::at_measure_destination(true,b"",false,exists,empty).unwrap()==3{return refuse("holds something")}
""")
    s=replace_between(s,"    fs::create_dir_all(directory).map_err","    let [core, current]",Path("oracle/adapter/stage.rs").read_text())
    path.write_text(s)
    path=src/"ratchets.rs"
    s=adapted(path)
    s=replace_between(s,"    let limits: Ratchets = toml::from_str","    let recorded =","""    let limits=settings(include_str!("../../ratchets.toml"))?;
""")
    s=s.replace("let recorded = device_limits()?;",'let recorded=measure_limits(include_str!("../../ledger.toml"))?;')
    s=replace_between(s,"    for &app in products {","    let swift_files:",Path("oracle/adapter/products.rs").read_text())
    s=replace_between(s,"    let pieces: toml::Value", "    match byte_debt(", """    let interim=engine_interim(&std::fs::read_to_string(root().join("pieces.toml")).map_err(|e|e.to_string())?)?;
""")
    s=replace_between(s,"        .filter(|path| path.extension()", "    for (name, files, limit)","""        .filter(|p| k::at_measure_scope(p.file_name().unwrap().as_encoded_bytes()).unwrap()!=0)
        .collect();
    let applier_files:Vec<_>=swift_files.iter().filter(|p|k::at_measure_scope(p.file_name().unwrap().as_encoded_bytes()).unwrap()==2).cloned().collect();
""")
    s=s.replace("s.lines().count()","k::at_measure_lines(s.as_bytes()).unwrap() as usize")
    s=s.replace("if lines > limit {","if k::at_ratchets_check(0,lines as u64,0,limit as u64,0).unwrap()!=0 {")
    s=s.replace('"pass": failures.is_empty()', '"pass": k::at_ratchets_check(failures.len() as u64,0,0,0,0).unwrap()==0')
    path.write_text(s)
    path=src/"ratchets/recording.rs"
    path.write_text(adapted(path))
    path=src/"ledger.rs"
    path.write_text(adapted(path))

def integration_key(work,tree,identity):
    import hashlib
    digest=hashlib.sha256(json.dumps(identity,sort_keys=True).encode())
    for path in [work/"measure.lsrk",work/"types.lsrk",Path("oracle/integrate.py"),
                 *sorted(Path("oracle/adapter").glob("*.rs")),
                 *[tree/r["rust_path"] for r in __import__("csv").DictReader(Path("coverage.csv").read_text().splitlines())]]:
        digest.update(path.read_bytes())
    return digest.hexdigest()

def normalized(r):
    return re.sub(r"finished in [0-9.]+s","finished",r.get("output",""))

def integration(work,tree,identity,force):
    import fcntl
    with (work/"pair.lock").open("a") as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        return paired(work,tree,identity,force)

def paired(work,tree,identity,force):
    key=integration_key(work,tree,identity)
    cache=work/"comparison.json"
    if force or not cache.exists() or json.loads(cache.read_text())["key"]!=key:
        root=workspace(work,tree)
        stock=suites(work,root,"stock")
        install(work,root)
        linked=suites(work,root,"overlay")
        for row in __import__("csv").DictReader(Path("coverage.csv").read_text().splitlines()):
            if row["kind"]=="test":
                assert (tree/row["rust_path"]).read_bytes()==(root/row["rust_path"]).read_bytes()
        matched=True
        for group,a in stock.items():
            b=linked[group]
            for field in ("passed","failed","ignored","filtered","exit"):
                if a[field]!=b[field]: matched=False
            if normalized(a)!=normalized(b): matched=False
            if not a["passed"] and not (group=="launch" and sys.platform!="darwin"): matched=False
        names={}
        for tag in ("stock","overlay"):
            log=(work/(tag+"lib.log")).read_text(errors="replace")
            names[tag]=re.findall(r"^test ((?:launch|ratchets)::\S+) \.\.\. (ok|FAILED)$",log,re.M)
        if names["stock"]!=names["overlay"] or len(names["stock"])!=(22 if os.name=="posix" else 17):
            matched=False
        report=dict(**identity,key=key,stock=stock,overlay=linked,measurement_cases=names,
                    matched=matched,claimed=False,skip="The termination test targets PID 1.")
        cache.write_text(json.dumps(report,indent=2)+"\n")
    report=json.loads(cache.read_text())
    Path("integration.json").write_text(json.dumps(report,indent=2)+"\n")
    if not report["matched"]: raise RuntimeError("stock and overlay differ or runs missing, see integration.json")
    return report
