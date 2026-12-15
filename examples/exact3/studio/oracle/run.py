"""Use a disposable workspace. Keep the reference tree and its tests intact."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / 'studio'
work.mkdir(parents=True, exist_ok=True)
tree = work / 'tree'
scratch = tempfile.TemporaryDirectory(dir=work)
env['TMPDIR'] = scratch.name
laser = env['LASER']
source = work / 'studio.lsrk'
raw = '\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines())
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'],
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              rust_pin=env['EXACT3_PIN'],source_sha256=hashlib.sha256(raw.encode()).hexdigest())
section = report['tools'] = {}
def run(*args,cwd=None):
    cmd = shlex.join(list(map(str,args))).replace(laser,'$LASER').replace(str(target),'$CARGO_TARGET_DIR')
    section.setdefault('commands',[]).append(cmd)
    print(cmd,flush=True)
    result = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'last.log').write_text(result.stdout)
    if result.returncode:
        raise RuntimeError(result.stdout[-4000:])
    return result.stdout

def prepare():
    rust = Path(env['RUST_TREE']).resolve()
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    ex = tree/'studio/examples'
    ex.mkdir(exist_ok=True)
    board = (rust/'studio/tests/board.rs').read_text()
    (ex/'inputs.rs').write_text(re.search(r'(?ms)^fn mock_scenario.*?^}',board)[0])
    shutil.copyfile('oracle/vectors.rs',ex/'vectors.rs')
    if env.get('STUDIO_PREBUILT')=='1':
        section['prebuilt']=True
    else:
        run('cargo','--config','profile.dev.package."*".opt-level=0','--config','profile.dev.debug=0','build','--offline','--locked','-p','exact-studio','--example','vectors',cwd=tree)
    answers = run(target/'debug/examples/vectors')
    (work/'vectors.lsrk').write_text(answers)
    if sys.argv[1:]==['capture']:
        Path('oracle/vectors.lsrk').write_text(answers)
    assert answers==Path('oracle/vectors.lsrk').read_text(), work/'vectors.lsrk'
    return answers

def main():
    global section
    report['rustc']=run('rustc','--version').strip()
    source.write_text(raw)
    section=report['rung1']={}
    proof=json.loads(run(laser,'verify',source,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    n=proof['lean_approved_sites']
    section.update(approved=n,residual=proof['lean_total_sites']-n)
    section=report['differential']={}
    answers=prepare()
    test=work/'suite.lsrk'
    test.write_text(raw+'\n'+answers)
    result=json.loads(run(laser,'test',test,'--json'))
    assert result['ok'] and result['passed']==answers.count('pub fn test_')>0
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    section.update(passed=result['passed'],arms=result['arms'])
    print(section)

try:
    main()
except Exception as exc:
    section['failure']=str(exc)
    raise
finally:
    (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
