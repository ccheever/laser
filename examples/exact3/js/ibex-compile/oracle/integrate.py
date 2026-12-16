from pathlib import Path
import os, shutil, subprocess, re, json, sys

env=os.environ
work=Path(env['CARGO_TARGET_DIR']).resolve()/'jic'
rust=Path(env['RUST_TREE']).resolve()
stage=Path(env.get('JIC_STAGE',work/'integration'))
assert stage.resolve()!=rust and work.parent.parent in stage.resolve().parents and not stage.is_symlink()
if not stage.exists():
    shutil.copytree(rust,stage,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
src=rust/'js/ibex-compile/src/lib.rs'
lib=stage/src.relative_to(rust)
adapter=Path('oracle/adapter/lib.rs').read_text()
test=src.read_text().split('#[cfg(test)]',1)[1]
assert not lib.is_symlink()
assert (stage/'android/session/tests/ibex_carrier.rs').read_bytes()==(rust/'android/session/tests/ibex_carrier.rs').read_bytes()
lib.write_text(adapter+'\n#[cfg(test)]'+test)
env['JIC_ABI']=str(work/'abi/jic.rs')
env['JIC_LIMIT']=str(work/'limit.rs')
env['CARGO_NET_OFFLINE']='true'
env['TMPDIR']=str(work)
# The linkage applies only to the staged adapter.
build=lib.parents[1]/'build.rs'
build.write_text('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("JIC_LINK").unwrap());println!("cargo:rerun-if-changed={}/libjic.a",std::env::var("JIC_LINK").unwrap());}\n')
env['JIC_LINK']=str(work)
Path(work/'limit.c').write_text('#include <stdio.h>\nextern unsigned laser_jic_package_max_functions(unsigned*);\nint main(void){unsigned n; if(laser_jic_package_max_functions(&n)) return 1; printf("%u",n);}\n')
subprocess.run(['cc','-ffp-contract=off','limit.c','libjic.a','-o','limit'],check=True,cwd=work)
Path(env['JIC_LIMIT']).write_bytes(subprocess.check_output(['./limit'],cwd=work))
results={}
for package in ('exact-js-ibex-compile','exact-android-session'):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,'--','--test-threads=1']
    if package=='exact-android-session':
        cmd[7:7]=['--features','ibex-carrier']
    log=work/(package+'.log')
    print(' '.join(cmd),flush=True)
    with log.open('w') as f:
        result=subprocess.run(cmd,cwd=stage,stdout=f,stderr=subprocess.STDOUT)
    lines=log.read_text()
    if not result.returncode and package=='exact-android-session':
        assert 'android_session_ibex_worker_runs_precompiled_ibc_off_ui_thread ... ok' in lines
    rows=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',lines)
    summary={k:sum(int(row[i]) for row in rows) for i,k in enumerate(['passed','failed','ignored'])}
    results[package]=dict(command=' '.join(cmd),exit=result.returncode,**summary)
    print(results[package],flush=True)
    if result.returncode or not summary['passed']:
        print(lines[-1800:],flush=True)
(work/'integration.json').write_text(json.dumps(results,indent=2))
assert all(not x['exit'] and x['passed'] and not x['failed'] for x in results.values())
