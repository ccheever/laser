"""Reproduce the dependent's failed cases in an unmodified pinned checkout."""
import collections, os, re, shlex, subprocess, sys
from pathlib import Path
from tree import tree
from integration import target_counts
from check import clean

def panics(log):
    return collections.Counter(re.findall(r"(?m)thread '([^']+)' .*?panicked at ([^\n]+?\.rs:\d+:\d+):",log))

def control(work):
    source=Path('oracle/failures/exact-session-verify.txt').read_text()
    names=sorted(re.findall(r'(?m)^test (.+?) \.\.\. FAILED$',source))
    targets=sorted(set(re.findall(r'(?m)^ +Running tests/([^ ]+)\.rs ',source)))
    assert len(names)==6 and len(targets)==5
    root=tree(work,'control')
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(root/'Cargo.toml'),
          '-p','exact-session-verify']+[s for t in targets for s in ('--test',t)]+['--','--exact']+names
    print(clean(shlex.join(cmd)),flush=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'control-target'),
             NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
    log=work/'control.log'
    with log.open('w') as stream:
        result=subprocess.run(cmd,env=env,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text(errors='replace')
    counts=target_counts(output)
    print(result.returncode,counts)
    detail=output[output.find('     Running tests/'):] if '     Running tests/' in output else output
    Path('oracle/failures/control.txt').write_text('\n'.join(s.rstrip() for s in clean(detail).splitlines())+'\n')
    assert result.returncode and counts['failed']==len(names) and not counts['passed']
    assert panics(output)==panics(source) and len(panics(source))==len(names)
    print('All six tests failed at the same Rust locations.')

if __name__=='__main__':
    control(Path(os.environ['TMPDIR']))
