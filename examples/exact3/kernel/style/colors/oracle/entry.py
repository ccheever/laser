"""Challenge the observed result of each binding against a separate stock process."""
from pathlib import Path
import re, os, subprocess, shutil
here=Path(__file__).parent

def challenge(c,env,required):
    probes=set(re.findall(r'"(ks_\w+)"',(here/'entry.inc').read_text()))
    assert required==probes, required^probes
    programs={}
    for folder in ("stock","integrated"):
        path=c.work/folder/"kernel/style/examples/colors_entry.rs"
        shutil.copy(here/"entry.inc",path)
        c.cargo(folder,"build","-p","exact-kernel-style","--example",path.stem,
                env=env if folder=="integrated" else None)
        programs[folder]=c.target/folder/"release/examples"/path.stem
    def invoke(folder,key,skip=False):
        trace=c.work/"entry.trace"
        trace.unlink(missing_ok=True)
        e=dict(os.environ,KS_TRACE_PATH=str(trace))
        if skip:e["KS_SKIP_K"]=key
        r=subprocess.run([programs[folder],key],capture_output=True,timeout=30,env=e)
        if folder=="integrated":
            assert key in trace.read_text().splitlines(),key
        return r.returncode,r.stdout,r.stderr
    refused={}
    for key in sorted(required):
        stock=invoke("stock",key)
        answer=invoke("integrated",key)
        poisoned=invoke("integrated",key,True)
        assert stock[0]==0 and stock[1] and stock==answer,(key,stock,answer)
        assert poisoned!=stock,(key,poisoned)
        exe=c.work/"substitution"
        c.run("rustc","--edition=2021",os.path.relpath(here/"substitute.inc"),"-o",exe,env=dict(KS_ENTRY=key))
        def result(fault,route):
            r=subprocess.run([exe,programs["integrated"],programs["stock"],fault,route],capture_output=True,timeout=30)
            return r.returncode,r.stdout,r.stderr
        def accepts(route):
            good=result("clean",route)
            changed=result("erase",route)
            assert good==stock,(key,good,stock)
            return changed!=stock
        assert accepts("forward"),key
        assert not accepts("replace"),key
        refused[key]=dict(skip_exit=poisoned[0],erase_refused=True,stock_substitution_refused=True)
    print("independent binding probes",len(refused),flush=True)
    return refused

def erase_after_call(path):
    """Perturb only after a successful native call, including its edit loans."""
    def wrap(m):
        name,params,body=m.groups()
        if 'Ok(out_ret)' not in body:return m[0]
        reset=[]
        for arg,ty in re.findall(r'(\w+): &mut ([^,]+)',params):
            if ty.startswith('['):reset.append(f'{arg}.fill(Default::default());')
            else:reset.append(f'*{arg}=Default::default();')
        hook='''
    static ERASE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ERASE.get_or_init(||std::env::var("KS_ERASE_K").as_deref()==Ok("%s")) {
        %s
        return Ok(Default::default());
    }
    Ok(out_ret)'''%(name,''.join(reset))
        return m[0].replace('Ok(out_ret)',hook)
    text=re.sub(r'(?ms)^pub fn (ks_\w+)\(([^\n]*)\) -> Result<[^\n]*?\{(.*?)^}',wrap,path.read_text())
    assert "KS_ERASE_K" in text
    path.write_text(text)
