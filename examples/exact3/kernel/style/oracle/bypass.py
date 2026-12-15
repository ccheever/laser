"""Inject a skipped K call at the binding boundary in a disposable test build."""
from pathlib import Path
import re,os,subprocess,hashlib

def instrument(path):
    # There is no switch in the timed build or in the library itself.
    def update(m):
        name=m[1]
        fault={'ks_position_try_fallbacks_default':'1',
               'ks_lib_diagnostic':'KsRequest{op:5,..Default::default()}',
               'ks_build_action':'KsRequest{op:6,..Default::default()}',
               'ks_build_space':'0'}.get(name,'Default::default()')
        return m[0]+'''
    static FAULT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *FAULT.get_or_init(|| {
        if let Some(path) = std::env::var_os("KS_TRACE_PATH") {
            use std::io::Write;
            let mut f=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
            writeln!(f, "%s").unwrap();
        }
        std::env::var("KS_SKIP_K").as_deref()==Ok("%s")
    }) {return Ok(%s);}
'''%(name,name,fault)
    text,count=re.subn(r'(?m)^pub fn (ks_\w+)\(.*?\) -> Result<.*?, LaserError> \{',update,path.read_text())
    assert count>0
    path.write_text(text)

def audit(work,target,run,abi,examples,required):
    tmp=work/"skip"
    tmp.mkdir(exist_ok=True)
    trace=tmp/"calls"
    host=tmp/"entry"
    root=work/"integrated/kernel/style"
    run("rustc","--edition=2021",root/"k_build.rs","-Ldependency="+str(abi),"--extern",
        "laser_style="+str(abi/"liblaser_style.rlib"),"-o",host)
    programs={name:target/"integrated/release/examples"/name for name in examples}
    programs['build']=host
    def invoke(exe,skip=None):
        trace.unlink(missing_ok=True)
        env=dict(os.environ,KS_TRACE_PATH=str(trace),OUT_DIR=str(tmp))
        if skip:env['KS_SKIP_K']=skip
        for name in ['schema.rs','forwarded.rs']:
            (tmp/name).unlink(missing_ok=True)
        result=subprocess.run([exe],env=env,cwd=root,capture_output=True,timeout=35)
        names=set(trace.read_text().splitlines()) if trace.exists() else set()
        digest=hashlib.sha256(result.stdout)
        if exe==host:
            for name in ['schema.rs','forwarded.rs']:
                if (tmp/name).is_file():digest.update((tmp/name).read_bytes())
        return names,digest.hexdigest(),result.returncode,result.stderr
    seen={}
    refused={}
    for name,exe in programs.items():
        names,positive,rc,err=invoke(exe)
        assert rc==0,(name,err[-500:])
        for key in sorted(names):
            seen.setdefault(key,[]).append(name)
            if key in refused: continue
            touched,negative,rc,_=invoke(exe,key)
            assert key in touched,(key,name)
            if rc!=0 or positive!=negative:
                refused[key]=dict(example=name,exit=rc,output_changed=positive!=negative)
    print("Skipped bindings",len(refused),"refused. Uncalled",sorted(required-seen.keys()),"survived",sorted(seen.keys()-refused.keys()),flush=True)
    assert required<=refused.keys(),sorted(required-refused.keys())
    assert seen.keys()==refused.keys(),sorted(seen.keys()-refused.keys())
    return refused
