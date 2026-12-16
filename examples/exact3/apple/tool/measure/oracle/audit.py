"""R9: compile an original-body replacement separately for every edited entry."""
from pathlib import Path
import json, re, shutil, subprocess, tempfile, hashlib, os
import integrate

def bodies(source):
    # Match nested Rust blocks, skipping literals and line comments.
    for m in re.finditer(r'^( *)(?:pub(?:\(crate\))? )?fn (\w+)\([^{]*?\{',source,re.M):
        i=m.end()
        depth=1
        for token in re.finditer(r'"(?:\\.|[^"\\])*"|//[^\n]*|[{}]',source[i:]):
            if token[0]=="{": depth+=1
            if token[0]=="}": depth-=1
            if not depth: break
        assert depth==0,m[2]
        end=i+token.start()
        yield m[2]+("Mark" if "read(value:" in m[0] else ""),i,end

def audit(work,tree,flags,only=False):
    folder=work/"audit"
    src=folder/"apple/tool/src"
    src.mkdir(exist_ok=True,parents=True)
    for name in ["ledger","ledger.rs","ratchets","ratchets.rs","launch.rs","lib.rs"]:
        origin=tree/"apple/tool/src"/name
        if origin.is_dir():shutil.copytree(origin,src/name,dirs_exist_ok=True)
        else:shutil.copy(origin,src)
    for name in ["applier_scope.rs","ledger.toml","ratchets.toml"]: shutil.copy(tree/"apple"/name,folder/"apple")
    integrate.install(work,folder)
    entries=[]
    fingerprints={}
    for name in ["launch.rs","ratchets.rs","ratchets/recording.rs","ledger.rs"]:
        path=src/name
        base=(tree/"apple/tool/src"/name).read_text()
        original={fn:base[i:j] for fn,i,j in bodies(base)}
        s=path.read_text()
        fingerprints[name]=hashlib.sha256(s.encode()).hexdigest()
        for fn,i,j in reversed(list(bodies(s))):
            if fn=="load" or fn not in original or s[i:j]==original[fn]:continue
            entries.append(name+"::"+fn)
            num=len(entries)
            adapter=s[i:j]
            s=s[:i]+f"""
    let _scope=crate::enter({num});
    #[cfg(any(stock,omit{num}))]
    {{ {original[fn]} }}
    #[cfg(not(any(stock,omit{num})))]
    {{ {adapter} }}"""+s[j:]
        if name=="ratchets.rs":s=s.replace("#[cfg(test)]\npub(crate) mod recording;","pub(crate) mod recording;")
        if name!="ledger.rs":s+="\n"+Path("oracle/audit_"+path.name).read_text()
        path.write_text(s)
    assert 0<len(entries)<63 and len(set(entries))==len(entries)
    bindings=(work/"abi/measure.rs").read_text().replace("LaserError::from_status(st)?;","LaserError::from_status(st)?; crate::witness();")
    (src/"instrumented.rs").write_text(bindings)
    shutil.copy("oracle/adapter_audit.rs",src)
    libs=[f for line in (work/"cargo.jsonl").read_text().splitlines() for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")]
    extra=[]
    for name in ["exact_op","exact_diag","libc","getrandom"]:
        lib=next(f for f in reversed(libs) if Path(f).name.startswith("lib"+name+"-"))
        extra.extend(["--extern",name+"="+lib])
    def build(tag):
        path=src/"audit"
        cmd=["rustc","--edition=2021","--cap-lints=allow","--cfg",tag,"adapter_audit.rs",*flags,*extra,"-Lnative="+str(work),"-lstatic=measure","-o",str(path)]
        subprocess.run(cmd,cwd=src,check=True)
        with tempfile.TemporaryDirectory(dir=folder) as tmp:
            trial=subprocess.run([path],cwd=tmp,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,timeout=30)
            if trial.returncode:raise RuntimeError(tag+" "+trial.stderr[-1500:])
            out,calls=trial.stdout.rsplit("calls ",1)
            return out,int(calls)
    stock,_=build("stock")
    observed,mask=build("linked")
    if observed!=stock:
        import difflib
        raise RuntimeError("".join(difflib.unified_diff(stock.splitlines(True),observed.splitlines(True)))[:1400])
    def missing(bits):
        return [name for i,name in enumerate(entries,1) if not bits & (1<<i)]
    if missing(mask):raise RuntimeError("missing K witnesses "+str(missing(mask)))
    print("Observed",len(entries),"adapter entries",flush=True)
    if only: return
    if fingerprints!=json.loads(Path("oracle/adapter-seal.json").read_text()):
        raise RuntimeError("changed adapter bodies require a source review, including unused K results")
    refused=[]
    for i,name in enumerate(entries,1):
        result,bits=build("omit"+str(i))
        if result!=stock or name not in missing(bits):raise RuntimeError("bad control "+name)
        refused.append(name)
    print("original-body controls refused",len(refused),flush=True)
    return dict(command="rustc --cfg omitN adapter_audit.rs",entries=len(entries),refused=len(refused),names=refused,overlay_sha256=fingerprints)
