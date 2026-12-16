import csv,hashlib, json, os, platform, random, re, shutil, subprocess, sys
from pathlib import Path
env=os.environ
env["CARGO_PROFILE_TEST_DEBUG"]="0"
root=Path.cwd()
work=Path(env['CARGO_TARGET_DIR']).resolve()/'graphics'
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
laser=env['LASER']
cmds=[]
if not __debug__:
    sys.exit('graphics checks require Python assertions')
def run(label,*args,cwd=work,fail=False):
    cmd=' '.join(map(str,args)).replace(laser,'laser').replace(str(work),'$WORK').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(str(root),'graphics').replace(str(env.get('RUST_TREE','@unset')),'$RUST_TREE')
    cmd=re.sub(r'\b[0-9a-f]{16}\b','<hash>',cmd)
    print(label,cmd[:120],flush=True)
    cmds.append(cmd)
    r=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(label+'.log')).write_text(r.stdout)
    if fail:
        assert r.returncode and 'FAIL test_cl_' in r.stdout,r.stdout[-900:]
    elif r.returncode:
        sys.exit(r.stdout[-1600:])
    return r.stdout

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

parts=Path('sources.txt').read_text().split()
snapshots=root.parents[2]/'base/snapshot'
base={}
for path in sorted(Path('vendor/base').rglob('*.lsrk')):
    rel=path.relative_to('vendor/base')
    matches=[v.name for v in sorted(snapshots.glob('[0-9][0-9][0-9]'))
             if (v/rel).is_file() and (v/rel).read_bytes()==path.read_bytes()]
    assert matches and matches[-1]==max(snapshots.glob('[0-9][0-9][0-9]')).name,'stale or unpublished '+str(path)
    base[str(path)]=matches[-1]
    print('base',matches[-1],path,flush=True)
sys.path.insert(0,str(root.parent/'oracle'))
import join
sys.path.pop(0)
shutil.copyfile(root.parent/'types.lsrk',work/'types.lsrk')
import deps
source=join.import_records(deps.assemble(join,root,parts))
native=work/'graphics.lsrk'
native.write_text(source)
log=run('build',laser,'build',native.name,'--release','--lean','--static-lib','libgraphics.a','--emit-abi','abi')
a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
pin=re.search(r'git=([a-f0-9]{40})',run('version',laser,'--version')).group(1)
assert pin==env['K_PIN']
ev=dict(compiler=pin,base=base,compiler_sha256=sha(Path(shutil.which(laser))),
        host=platform.platform(),rung1=dict(approved=a,residual=n-a,source=sha(native),commands=cmds[:]))
if 'library' in sys.argv: sys.exit(0)
cmds.clear()
tree=Path(env['RUST_TREE']).resolve()
with Path('coverage.csv').open() as f:
    coverage=list(csv.DictReader(f))
for row in coverage:
    lines=(tree/row['rust_path']).read_bytes().count(b'\n')
    assert int(row['rust_lines'])==lines,row
    assert row['status']==('replayed' if row['kind']=='test' else 'complete'),row
ev['coverage_sha256']=sha(Path('coverage.csv'))
rust=tree/'contract/lower'
ev.update(exact3=env['EXACT3_PIN'],rustc=run('rustc','rustc','--version').strip())
svg=(rust/'src/svg.rs').read_text()
pure=svg[svg.index('pub(crate) const FE'):svg.index('/// Whether an attribute is an SVG')]
words=set(re.findall('"([a-zA-Z0-9]+)"',pure))
words.update(re.findall(r'\b[A-Za-z]+\b',(rust/'tests/svg_conditions.rs').read_text()))
words.update(['','a b','fe','feFunc','e','Circle','svg ','rect x','feMergeNod','feMergeNodee'])
rng=random.Random(1254)
words.update(w[:rng.randrange(len(w)+1)] for w in sorted(words))
(work/'words').write_text('\n'.join(sorted(words))+'\n')
(work/'driver.rs').write_text(pure+(root/'oracle/tags.rs').read_text())
if 'bench' in sys.argv:
    run('bench-link','rustc','--edition=2024','-O','--cfg','bench','driver.rs','-L','.','-l','static=graphics')
    samples=run('bench',shutil.which('time'),*(['-l'] if sys.platform=='darwin' else ['-f','peak_rss_kib=%M']),'./driver')
    print('SVG tags x100, Rust ns / K ns / hits',samples)
    (work/'baseline.txt').write_text(samples)
    sys.exit(0)
run('link','rustc','--edition=2024','driver.rs')
raw=run('vectors','./driver')
fixture=Path('oracle/tags.tsv')
(work/'tags.tsv').write_text(raw)
assert raw==fixture.read_text()
cases=[]
for row in raw.splitlines():
    t,e,i,o,l=row.split('\t')
    s='b'+json.dumps(t)
    cases.extend([f'cl_svg_is_element({s})=={e}', f'cl_svg_in_svg(inside: true,parent: {s})=={i}',
                  f'cl_svg_in_svg(inside: false,parent: {s})=={o}', f'cl_svg_is_length_prop({s})=={l}'])
import overlay,replay
if 'explore' in sys.argv:
    overlay.integrate(tree,work,run,explore=True)
    sys.exit()
fixture=Path('oracle/vectors.jsonl')
rows=fixture.read_text().splitlines()
if not {'portable','quick'}.intersection(sys.argv):
    captured=overlay.harvest(tree,work,run)
    (work/'vectors.jsonl').write_text('\n'.join(captured)+'\n')
    assert rows==captured, 'Rust vector drift'
    assert len(rows)>2500 and sum(json.loads(r)[0]=='tree' for r in rows)>=347
tests=replay.suite(rows,cases)
def parity(prefix,body,fail=False):
    (work/'test.lsrk').write_text(body+tests)
    log=run(prefix,laser,'test','test.lsrk','--pilot-fuel','200000000',fail=fail)
    if not fail:
        count=tests.count('pub fn test_')
        assert f'{count}/{count} passed' in log,log[-600:]
        print(log[-180:])
parity('test',source)
if 'quick' in sys.argv: sys.exit()
names=re.findall(r'pub fn (test_cl_\w+)',tests)
wasm=['build','test.lsrk','--target=wasm32','--wasm-ld-arg=-zstack-size=262144','--release','--lean']
for name in names: wasm.extend(['--wasm-export','laser_'+name])
run('wasm',laser,*wasm)
print(run('wasm_test','node',root/'oracle/wasm.js',str(len(names))))
if 'portable' in sys.argv: sys.exit()
import mutate
edits=[('tags','inside and cl_graphics_has','inside or cl_graphics_has'),('tree','if arms>=32','if arms>=31')]
for i,(group,before,after) in enumerate(edits):
    assert before in source
    (work/'seed.lsrk').write_text(mutate.focused(source.replace(before,after)+tests,group))
    run('seed'+str(i),laser,'test','seed.lsrk','--pilot-fuel','200000000',fail=True)
implementation=[p for p in parts if not p.startswith('vendor/')]
cmds.append('python3 -B oracle/mutate.py '+' '.join(implementation))
ev['trials_sha256']=sha(Path('oracle/trials.tsv'))
results=mutate.exercise(root,work,implementation)
with Path('mutation-survivors.tsv').open() as f:
    accepted={(r['file'],r['line'],r['mutation']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
survivors={(r['file'],r['line'],r['was']+' -> '+r['became']) for r in results if r['result']=='SURVIVED'}
assert survivors==accepted,(survivors,accepted)
ev['rung2']=dict(commands=cmds[:],vectors=len(cases)+len(rows),tests=len(names),wasm=len(names),
    vector_sha256=sha(fixture),test_sha256=sha(work/'test.lsrk'),seeded=len(edits)+len(results),
    rejected=len(edits)+len(results)-len(survivors),equivalent=sorted(survivors),
    kmutate=[{k:v for k,v in r.items() if k not in ('seconds','source')} for r in results])
cmds.clear()
ev['rung3']=overlay.integrate(tree,work,run)
ev['rung3']['commands']=cmds[:]
ev['rung3']['generator_sha256']=sha(Path('oracle/generated.rs'))
ev['rung3']['abi_sha256']=sha(work/'abi/graphics.rs')
ev['rung3']['bindings_sha256']=sha(work/'bindings.rs')
report=json.dumps(ev,indent=2)+'\n'
(work/'evidence.json').write_text(report)
# The lead creates an input snapshot without evidence and collects it there.
if not Path('evidence.json').exists():
    Path('evidence.json').write_text(report)
