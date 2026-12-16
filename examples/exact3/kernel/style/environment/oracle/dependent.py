"""Run an additional unmodified dependent that constructs the environment."""
import json, os, re, shutil, sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import check as c

work = c.work = c.target/'environment-run'
abi = work/'abi'

def prepare(key):
    # Extend the lead's workspace with the two crates and test fixtures.
    w=work/key
    for part in ('forma','plan','apps/forma-starter','diag/fixtures/forma.inherit-computed'):
        shutil.copytree(c.rust/part,w/part,dirs_exist_ok=True)
    manifest=w/'Cargo.toml'
    text=manifest.read_text()
    if '"forma"' not in text:
        manifest.write_text(text.replace('members=[','members=["forma","plan",'))
    # The additional packages are a subset of the pinned Rust lockfile.
    lock=Path('oracle/Cargo.lock').read_text()
    wanted={'arcstr','exact-forma','exact-plan','form_urlencoded','percent-encoding','simdutf8','triomphe'}
    for part in (c.rust/'Cargo.lock').read_text().split('[[package]]')[1:]:
        name=part.split('"')[1]
        if name in wanted:
            lock+='\n[[package]]'+part.replace('"sha2 0.10.9"','"sha2"')
            wanted.remove(name)
    assert not wanted,wanted
    (w/'Cargo.lock').write_text(lock)

def test():
    trace=work/'forma.calls'
    flags=f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,KS_TRACE_PATH=str(trace))
    for key in ('stock','integrated'):
        prepare(key)
        trace.write_text('')
        log=c.cargo(key,'test','-p','exact-forma','--','--nocapture','--test-threads=1',env=env if key=='integrated' else None)
        rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out',log)
        assert rows and all(a==b==d=='0' for _,a,b,d in rows),log
        c.stage[key]=sum(int(row[0]) for row in rows)
        print('exact-forma',key,c.stage[key],flush=True)
    assert c.stage['stock']==c.stage['integrated']>0
    calls=c.stage['bindings']=sorted(set(trace.read_text().splitlines()))
    assert 'ks_env_new' in calls,calls
    print('exact-forma',calls,flush=True)
    trace.write_text('')
    log=c.run('cargo','test','--release','--offline','--locked','--manifest-path',
              work/'integrated/Cargo.toml','--target-dir',c.target/'integrated',
              '-p','exact-forma','--','--nocapture','--test-threads=1',env=dict(env,KS_SKIP_K='ks_env_new'),rejected=True)
    assert 'ks_env_new' in trace.read_text().splitlines()
    failures=[line.strip() for line in log.splitlines() if line.endswith(' ... FAILED')]
    assert failures and 'test result: FAILED.' in log,log
    c.stage['failed_without_constructor']=failures
    print('failed without ks_env_new',len(failures),flush=True)

if __name__=='__main__':
    c.stage=c.report['rung3']
    try:
        c.report['compiler_pin']=c.run('git','rev-parse','--verify',os.environ['K_PIN']+'^{commit}').strip()
        c.report['rustc']=c.run('rustc','--version').strip()
        c.report['group']='environment'
        import hashlib
        c.report['library_source_sha256']=hashlib.sha256((work/'style.lsrk').read_bytes()).hexdigest()
        test()
    except Exception as e:
        c.report['failures'].append(repr(e))
        raise
    finally:
        Path('environment/dependent.json').write_text(json.dumps(c.report,indent=2)+'\n')
