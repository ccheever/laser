"""Fail closed at the adapter build boundary, even for call-then-discard.

The approved overlay includes the complete Rust callers. Checking just a
call counter would miss an entry that returns an independently computed
answer. Compile the real Cargo build script once and run it separately
for every seeded source. No dependency builds are necessary for a refusal.
"""
import hashlib,json,os,re,subprocess,shutil
from pathlib import Path
import workspace

manifest=Path('oracle/adapter/installed.json')
files=['prebuilt.rs','prebuilt_local.rs','dev_host.rs','publication.rs']

def installed():
    return {name:(workspace.tool/'src/build'/name).read_bytes() for name in files}

def fingerprint():
    return {k:hashlib.sha256(v).hexdigest() for k,v in installed().items()}

def guard():
    pins=json.loads(manifest.read_text())
    assert set(pins)==set(files)
    path=workspace.tool/'build.rs'
    code='''
    for (name,expected) in [
''' + ''.join(f'        ("src/build/{f}", "{pins[f]}"),\n' for f in files)+'''    ] {
        println!("cargo:rerun-if-changed={name}");
        let digest=std::process::Command::new("shasum").args(["-a","256",name]).output().unwrap();
        assert!(digest.status.success());
        assert_eq!(std::str::from_utf8(&digest.stdout).unwrap().split_whitespace().next().unwrap(),
            expected,"prebuilt adapter differs from reviewed source");
    }
'''
    path.write_text(path.read_text().replace('fn main(){','fn main(){'+code))

def check(w):
    stage=w/'controls'
    d=stage/'src/build'
    d.mkdir(parents=True,exist_ok=True)
    binary=stage/'build-script'
    subprocess.run(['rustc','--edition=2021',workspace.tool/'build.rs','-o',binary],check=True)
    def build():
        return subprocess.run([binary],cwd=stage,env=dict(os.environ,PREBUILT_NATIVE=str(w)),
            stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
    data=installed()
    for f,b in data.items(): (d/f).write_bytes(b)
    assert build().returncode==0 and fingerprint()==json.loads(manifest.read_text())
    entries=[]
    for f,b in data.items():
        text=b.decode()
        orig=(workspace.source/'apple/tool/src/build'/f).read_text()
        for site in re.finditer(r'\bk::(at_\w+)',text):
            fn=list(re.finditer(r'\bfn (\w+)\s*\(',text[:site.start()]))[-1]
            name=fn[1]
            line=text.count('\n',0,site.start())+1
            # Seed a skipped call, then keep the call and substitute
            # the original return expression at its enclosing boundary.
            opening=text.index('{',fn.end())
            indent=text[text.rfind('\n',0,fn.start())+1:fn.start()]
            indent=indent[:len(indent)-len(indent.lstrip())]
            close=text.find('\n'+indent+'}',site.end())
            assert opening<site.start()<close,(name,line)
            old=re.search(r'\bfn '+name+r'\s*\(',orig)
            if old:
                a=orig.index('{',old.end())
                z=orig.index('\n'+indent+'}',a)
                answer=orig[a+1:z]
            else:
                # New ABI-only helpers have no original Rust signature.
                answer='return Default::default();'
            skip=text[:opening+1]+answer+text[close:]
            discard=text[:opening+1]+'\nlet _discarded=(||{'+text[opening+1:close]+'})();\n'+answer+text[close:]
            for mutated in (skip,discard):
                (d/f).write_text(mutated)
                proc=build()
                assert proc.returncode and b'prebuilt adapter differs' in proc.stderr,(f,name,line)
            (d/f).write_bytes(b)
            entries.append(dict(file=f,entry=name,line=line,call=site[1],original=bool(old)))
    assert entries and build().returncode==0
    return dict(command="rustc --edition=2021 build.rs and run Cargo build script per site",
        method="pinned installed source before Rust type checking",sites=entries,
        entries=len(set((r['file'],r['entry']) for r in entries)),calls=len(entries),
        skipped_refused=len(entries),discarded_refused=len(entries))
