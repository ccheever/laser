"""Run a second test binary with a selectable early return at each native boundary."""
from pathlib import Path
import re, subprocess, os

def controls(work,cmd,run):
    raw=(work/'abi/android.rs').read_text()
    names=[]
    def instrument(match):
        name=match[1]
        names.append(name)
        return match[0]+'''
    if std::env::var("AT_SKIP").as_deref()==Ok("'''+name+'''") {
        eprintln!("skipped '''+name+'''");
        return Ok(Default::default())
    }
'''
    code=re.sub(r'(?m)^pub fn (at_\w+|cl_plan_uses_native_views|cl_plan_uses_vectors|ms_assemble_android_manifest)\(.*? \{$',instrument,raw)
    assert names and len(names)==len(set(names))
    (work/'switch.rs').write_text(code)
    # Only shorten loops in this extra negative control. Its unmodified arm
    # must still match the complete corpus before enabling a single bypass.
    driver=(work/'parts.rs').read_text()
    driver=re.sub(r'0\.\.(?:1_000_000|1000000|83334) \{','0..64 {',driver)
    (work/'controls.rs').write_text(driver)
    binary=work/'controls'
    run(*cmd[:7],'-o',binary,*cmd[9:],work/'controls.rs',env=dict(os.environ,AT_BIND=str(work/'switch.rs')))
    good=subprocess.run([binary],capture_output=True,text=True,env=dict(os.environ,AT_SKIP=''))
    assert not good.returncode and good.stdout==Path('oracle/parts.vec').read_text(),good.stderr
    killed=[]
    for name in names:
        trial=subprocess.run([binary],capture_output=True,text=True,timeout=20,env=dict(os.environ,AT_SKIP=name))
        if trial.returncode and 'skipped '+name+'\n' in trial.stderr and 'assertion' in trial.stderr:
            killed.append(name)
        else: print('undetected',name,trial.returncode,trial.stderr[-160:],flush=True)
    assert killed==names,sorted(set(names)-set(killed))
    return killed
