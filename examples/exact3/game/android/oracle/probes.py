"""One skipped call per generated Android binding, in an isolated executable."""
import os
import re
import subprocess

def check_calls(work,oracle,options,evidence):
    source=(work/'abi/api.rs').read_text()
    entries=[]
    def inject(match):
        name=match[1]
        entries.append(name)
        return match[0]+'\n    if std::env::var("GA_SKIP").as_deref()==Ok("'+name+'"){return Ok(Default::default());}'
    path=work/'probes.rs'
    path.write_text(re.sub(r'^pub fn (ga_\w+)\(.*?\{',inject,source,flags=re.M))
    assert entries
    env=dict(os.environ,GA_PROBES=str(path),GA_SKIP='')
    program=work/'calls'
    subprocess.run(options+['--crate-name','calls','-L','native='+str(work),'-l','static=ga',
        oracle/'adapter/probes.rs.in','-o',program],env=env,cwd=work,check=True)
    subprocess.run([program],env=env,cwd=work,check=True)
    for name in entries:
        env['GA_SKIP']=name
        p=subprocess.run([program],cwd=work,env=env,stderr=subprocess.PIPE,timeout=10)
        assert p.returncode==101 and b'assertion' in p.stderr,(name,p.stderr)
    evidence['commands'].append('rustc oracle/adapter/probes.rs.in with isolated generated bindings, then one GA_SKIP per Android export')
    evidence['binding_skips_refused']=entries
    print(len(entries),'binding skips refused',flush=True)
