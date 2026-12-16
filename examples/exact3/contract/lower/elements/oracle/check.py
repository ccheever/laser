import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
lower = root.parent
sys.path.insert(0, str(lower/'oracle'))
import join
from parity_report import parity_report

env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve()/'elements'
work.mkdir(exist_ok=True, parents=True)
env.update(TMPDIR=str(work), CARGO_PROFILE_TEST_DEBUG='0', RUST_TEST_THREADS='2')
laser = env['LASER']
commands = []
if not __debug__:
    sys.exit('Run with Python assertions enabled')

def run(label, *cmd, cwd=work, fault=False):
    line = ' '.join(map(str, cmd)).replace(laser,'laser').replace(str(work),'$WORK').replace(str(root),'$GROUP')
    commands.append(line)
    print(label, line[:130], flush=True)
    proc = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(label+'.log')).write_text(proc.stdout)
    if fault:
        assert proc.returncode == 1 and json.loads(proc.stdout)['failed']>0, proc.stdout[-800:]
    elif label.startswith('km-') and proc.returncode==1 and 'SURVIVED' in proc.stdout and '0 timed out' in proc.stdout:
        print(proc.stdout,flush=True)
    elif proc.returncode:
        sys.exit(proc.stdout[-2400:])
    return proc.stdout

def stage(tree, dest):
    for sub, skip in [('', 'contract'), ('contract','lower')]:
        (dest/sub).mkdir(exist_ok=True, parents=True)
        for p in (tree/sub).iterdir():
            if p.name in (skip,'.git','target'): continue
            link = dest/sub/p.name
            if link.is_symlink(): link.unlink()
            link.symlink_to(p)
    crate = dest/'contract/lower'
    if crate.exists(): shutil.rmtree(crate)
    shutil.copytree(tree/'contract/lower', crate)
    return crate

def harvest(tree):
    dest = work/'reference'
    crate = stage(tree,dest)
    original = (crate/'tests/attr_cuts.rs').read_text()
    assert r'p\n      strong \"Words\" color-scheme=\"dark\"' in original
    helper = original[original.index('use contract_lower'):original.index('const SVG:')]
    (crate/'tests/elements.rs').write_text(helper + (root/'oracle/harvest.rs').read_text()+private.input_source(root,crate))
    log = run('harvest','cargo','test','--offline','--locked','-p','contract-lower','--test','elements','--','--nocapture',cwd=dest)
    rows = re.findall(r'ELEMENT\t([^\n]+)',log)
    assert rows
    gestures=re.findall(r'GESTURE\t([^\n]+)',log)
    assert gestures
    (work/'gesture.jsonl').write_text('\n'.join(gestures)+'\n')
    return '\n'.join(rows)+'\n'

def replay(raw):
    calls = []
    for line in raw.splitlines():
        p,t,mapped,answer = line.split('\t')
        calls.append(f'  if cl_elements_inline(tag: b"{t}",parent: b"{p}")!={answer}: return false')
    return '\npub fn test_cl_elements_inline() -> bool:\n'+'\n'.join(calls)+'\n  return true\n'

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

parts = (root/'sources.txt').read_text().split()
shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
import predicates,private
import deps
body = deps.source(root,join,parts)
lib = work/'elements.lsrk'
lib.write_text(body)
version = run('version',laser,'--version')
pin = re.search('git=([a-f0-9]{40})',version)[1]
assert pin == env['K_PIN']
log = run('build',laser,'build',lib.name,'--lean','--release','--static-lib','libelements.a','--emit-abi','abi')
counts = re.search(r'LEAN (\d+)/(\d+)',log) or re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',log)
a,n = map(int,counts.groups())
ev = dict(host=platform.platform(),compiler=pin,source=sha(lib),
          rung1=dict(approved=a,residual=n-a,commands=commands[:]))
if 'library' in sys.argv: sys.exit()
commands.clear()
tree = Path(env['RUST_TREE']).resolve()
ev.update(exact3=env['EXACT3_PIN'],rustc=run('rustc','rustc','--version').strip(),
          reference=sha(tree/'contract/lower/src/nodes.rs'))
import integration
if 'observe' in sys.argv:
    print(integration.paired(root,work,tree,run,stage,True))
    sys.exit()
import bind
bind.binding_source(tree,work,root)
if 'bench' in sys.argv:
    run('bench_build','rustc','--edition=2021','-O','--cfg','bench','bind.rs','-L','.','-lstatic=elements')
    print(run('bench',shutil.which('time'),*(['-l'] if sys.platform=='darwin' else ['-f','peak_kib=%M']),'./bind'))
    sys.exit()
bound=(root/'oracle/bind.tsv').read_text()
if not {'quick','mutate'}.intersection(sys.argv):
    run('bind_build','rustc','--edition=2021','-O','bind.rs')
    assert run('bind','./bind')==bound
vectors = root/'oracle/inline.tsv'
raw = vectors.read_text() if {'quick','mutate'}.intersection(sys.argv) else harvest(tree)
(work/'inline.tsv').write_text(raw)
if 'capture' in sys.argv: sys.exit()
assert raw == vectors.read_text()
gestures=(root/'oracle/gesture.jsonl').read_text()
if not {'quick','mutate'}.intersection(sys.argv): assert gestures==(work/'gesture.jsonl').read_text()
tests = predicates.cases()+private.replay(gestures,private.literals(tree))+replay(raw)+bind.binding_tests(bound)+''.join((root/'oracle'/p).read_text() for p in ['frames.lsrk','cases.lsrk'])
if 'mutate' in sys.argv:
    import mutate
    mutate.sweep(root,work,sys.argv[2:] or parts,tests,body,run)
    sys.exit()
names = re.findall(r'pub fn (test_cl_\w+)',tests)
(work/'suite.lsrk').write_text(body+tests)
print(parity_report(run('parity',laser,'test','suite.lsrk','--json'),'suite.lsrk',names))
if 'quick' in sys.argv: sys.exit()
flags = [v for name in names for v in ['--wasm-export','laser_'+name]]
run('wasm',laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*flags)
assert int(run('wasm_test','node',root/'oracle/wasm.js',*names))==len(names)
fault = body.replace('or cl_same(a: parent,b: b"p")','')
assert fault!=body
(work/'fault.lsrk').write_text(fault+tests)
run('drop_p',laser,'test','fault.lsrk','--json',fault=True)
(work/'fault.lsrk').write_text(body.replace('winners[slots.at(bucket)]=i','winners[slots.at(bucket)]=0')+tests)
run('lose_last',laser,'test','fault.lsrk','--json',fault=True)
ev['rung2']=dict(commands=commands[:],vectors=len(raw.splitlines())+len(bound.splitlines())+len(gestures.splitlines()),tests=len(names),wasm=len(names),rejected=2)
commands.clear()
ev["rung3"]=integration.paired(root,work,tree,run,stage)
ev["rung3"]["commands"]=commands[:]
(root/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
