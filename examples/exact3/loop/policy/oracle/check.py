import replay as vectors
import mutations, suite, tree as indexed
from collections import Counter
import hashlib
import os, json, shutil, subprocess, sys, tempfile, platform, re
from pathlib import Path

root = Path.cwd()
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR'])
work = target/'policy'
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
tree = Path(os.environ.get('RUST_TREE','')).resolve()
if mode in ('fast','fault'):
    tmp = tempfile.TemporaryDirectory()
    work = Path(tmp.name)
os.environ['POLICY_BUILD'] = str(work)

def run(cmd, cwd=work, fail=False, env=None):
    p = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True, env=env)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:], p.stderr[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def stage():
    shutil.copy(os.getenv('POLICY_TYPES','../types.lsrk'),work)
    source = '\n'.join(Path(n).read_text() for n in Path('order').read_text().splitlines())
    modules=['base/fields','base/number','base/text','toml/reader','toml/position','toml/diagnostic','toml/render','toml/projection']
    joined='\n'.join(line for m in modules for line in Path('vendor/'+m+'.lsrk').read_text().splitlines() if not line.startswith('from "'))
    (work/'base.lsrk').write_text(joined+'\n')
    names=re.findall(r'^from "(?!types).*?" import (.+)',source,re.M)
    source='from "base.lsrk" import '+', '.join(names)+'\n'+re.sub(r'^from "(?!types).*?\n','',source,flags=re.M)
    (work/'policy.lsrk').write_text(source)
    return source

def build():
    result={}
    for name,args in [('native',['--emit-abi','abi','--static-lib','libpolicy.a']),
                      ('wasm32',['--target=wasm32','-o','policy.wasm'])]:
        cmd=[laser,'build','policy.lsrk','--release','--lean','--json',*args]
        val=json.loads(run(cmd))
        assert val['ok'] and val['verification_mode']=='lean4'
        result[name]=dict(command='laser '+' '.join(cmd[1:]),approved=val['lean_approved'],
                          residual=val['lean_total']-val['lean_approved'])
    return result

def rows(generate=False):
    cmd=['cargo','build','--offline','--locked','--release','-p','exact-loop','--lib','--message-format=json']
    lines=run(cmd,tree)
    libs={}
    deps=set()
    for row in map(json.loads,lines.splitlines()):
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                libs[row['target']['name']]=Path(f)
                deps.add(Path(f).parent)
    if generate:
        bounds=(tree/'loop/src/pieces.rs').read_text()
        (work/'bounds.rs').write_text(bounds[bounds.index('pub(crate) const REPLAY_SECTIONS'):bounds.index('#[cfg(test)]\nmod tests;')])
        run(['rustc','--edition=2021','-O','-Cpanic=abort',root/'oracle/generate.rs',
            *['--extern='+name+'='+str(libs[name]) for name in ('exact_loop','toml','exact_piece_table','serde_json')],
            *['-Ldependency='+str(d) for d in sorted(deps)],'-L.','-lstatic=policy'])
        return json.loads(run(['./generate']))
    run(['rustc','--edition=2021','-O','-Cpanic=abort',root/'oracle/rows.rs','--extern','exact_loop='+str(libs['exact_loop']),
         *['-Ldependency='+str(d) for d in sorted(deps)],'-L.','-lstatic=policy'])
    data=run(['./rows',mode])
    if mode=='bench':
        print(data)
        Path('oracle/bench.csv').write_text(data)
        sys.exit()
    compare('rows',data)
    return ' '.join(cmd)

def compare(name,data):
    f=Path('oracle',name)
    if mode=='capture': f.write_text(data)
    assert f.read_text()==data,name

def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def replay():
    pool,paths,*cases=Path('oracle/rows').read_text().splitlines()
    words=json.loads(paths)
    lines=['pub fn test_lo_policy_lookup() -> bool:', '\tfacets no_gc, fuel',
           f'\tvar v: FixedArray[u64,{len(words)}]=fixed_new()',f'\tlet pool={literal(pool)}']
    for i,x in enumerate(words): lines.append(f'\tv[{i}]={x}')
    for row in cases:
        answer,s=row.split('\t')
        lines.append(f'\tif lo_policy_row(paths: v.as_slice(), text: pool, path: {literal(s)})!={answer}: return false')
    return '\n'.join(lines+['\treturn true','',Path('oracle/private.lsrk').read_text(),*vectors.tests()])

def test(source,fail=False):
    (work/'replay.lsrk').write_text(source+'\n'+replay())
    result=json.loads(run([laser,'test','replay.lsrk','--json','--native-timeout-ms','3600000','--pilot-fuel','200000000'],fail=fail))
    assert result['entry_errors']==0 and len(result['entries'])==1
    assert all(e['status']=='complete' for e in result['entries'])
    if fail: assert result['failed']>0
    else: assert result['ok'] and result['passed'] and len(result['arms'])==3
    return result

def wasm(source,mutant=False):
    src=source+"\n"+replay().replace("pub fn test_", "@export_abi\npub fn test_")
    (work/"tests.lsrk").write_text(src)
    run([laser,"build","tests.lsrk","--dev","--lean","--wasm-ld-arg","-zstack-size=2097152","--target=wasm32","-o","tests.wasm"])
    cmd=["node",root/"oracle/wasm.js"]
    if mutant:
        p=subprocess.run(cmd,cwd=work,capture_output=True,text=True)
        assert p.returncode and 'laser_test_lo_policy_' in p.stderr,p
        return
    return int(run(cmd))

def vendors():
    digests={}
    snapshot=max((d for d in Path('../../base/snapshot').iterdir() if d.name.isdigit()),key=lambda d:int(d.name))
    print('checking vendored base against',snapshot,flush=True)
    for path in sorted(Path('vendor').glob('*/*.lsrk')):
        group=path.parent.name
        name=path.name.replace('piece_records','types')
        if group=='piece_table':
            original=Path('../../piece-table')/name
        elif group=='toml':
            original=snapshot/'toml'/name
            if not original.exists():
                original=Path('../../base/toml')/name
                print(path,'uses the published base/toml module outside the snapshot',flush=True)
        else:
            original=snapshot/name
        digests[str(path)]=hashlib.sha256(path.read_bytes()).hexdigest()
        assert original.read_bytes()==path.read_bytes(),path
        print(path,'matches',original,flush=True)
    return digests

def metadata():
    cmd=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    packages=json.loads(run(cmd,tree))['packages']
    assert any(p['name']=='exact-loop' for p in packages)
    deps=[p['name'] for p in packages if any(d['name']=='exact-loop' for d in p['dependencies'])]
    return dict(command=' '.join(cmd),packages=len(packages),dependents=deps)

import review
standard_replay=replay
replay=lambda: standard_replay()+'\n'+'\n'.join(review.tests())

if os.getenv('POLICY_SAMPLE','transition')=='transition':
    original_replay=replay
    replay=lambda: original_replay()+'\n'+Path('oracle/transition.lsrk').read_text()

source=stage()
import fast
source,replay=fast.corpus(source,replay,mode)
if os.getenv('POLICY_SAMPLE','owners')=='owners':
    previous=replay
    replay=lambda: previous()+'\n'+Path('oracle/owners.lsrk').read_text()
if mode=='build':
    print(build())
    sys.exit()
if mode in ('fast','fault'):
    print(wasm(source))
    sys.exit()
ev=dict(group='policy',host=platform.platform(),laser=run([laser,'--version']).strip(),
        rustc=run(['rustc','--version']).strip(), exact3=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN'])
assert os.getenv('K_PIN','') in ev['laser'] and ev['rustc'].startswith('rustc 1.100.1 ')
assert ev['exact3']=='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'
run(['rustc','--edition=2021','-O',root/'oracle/escapes.rs'])
escaped=run(['./escapes'])
assert escaped in source
ev['debug_table_bytes']=escaped.count('\\x')
ev['vendor']=vendors()
ev['workspace']=metadata()
ev['lean']=build()
print(ev['lean'],flush=True)
if mode in ('retry','census','direct','extra'):
    import runpy
    os.environ['POLICY_CENSUS']=str(int(mode=='census'))
    os.environ['POLICY_DIRECT']=str(int(mode=='direct'))
    os.environ['POLICY_EXTRA']=str(int(mode=='extra'))
    runpy.run_path('oracle/retry.py')
if mode=='full':
    result=suite.complete()
    print(result)
    import full
    sys.exit(int(not full.same(result)))
if mode in ('quick','controls'):
    import paired
    print(paired.check(mode))
    sys.exit()
if mode=='generate':
    print(rows(True))
    sys.exit()
ev['oracle']=rows()
if mode=='k':
    suite.install('stock')
else:
    ev['selected']=suite.compare(mode=='capture')
    import portability
    ev['portability']=portability.check(suite.records())
ev['tree']=indexed.tree(work,laser,run,mode)
print(ev['tree'],flush=True)
checked=test(source)
ev['tests']=checked['passed']
ev['arms']=checked['arms']
ev['command']='laser test replay.lsrk --json --native-timeout-ms 3600000 --pilot-fuel 200000000'
ev['queries']=len(Path('oracle/rows').read_text().splitlines())-2
ev['vectors']=Counter(json.loads(line)[0] for name in ['owners','pieces']
                      for line in Path('oracle',name+'.jsonl').read_text().splitlines())
ev['wasm']=wasm(source)
ev['wasm_command']='laser build tests.lsrk --dev --lean --wasm-ld-arg -zstack-size=2097152 --target=wasm32 -o tests.wasm && node oracle/wasm.js'
assert ev['tests']==ev['wasm']
print(ev['tests'],ev['vectors'],flush=True)
ev['generated']=rows(True)
ev['generated']['command']='bash check.sh generate'
print(ev['generated'],flush=True)
import paired, stamp
ev['paired']=paired.check(mode)
print(ev['paired'],flush=True)
ev['sweep_hashes']={name:stamp.verify(name) for name in ['review','core','owners','transition',*[
    Path(f).stem for f in Path('order').read_text().splitlines()
    if f not in Path('oracle/sweep/core.order').read_text().splitlines()]]}
ev['refused']=json.loads(Path('oracle/baseline.json').read_text())['refused']
assert ev['refused']==list(mutations.faults)
ev['named_source']='oracle/baseline.json plus current per-file reruns'
ev['named_refresh']={}
for path in sorted(Path('oracle/sweep').glob('*-named.json')):
    src=Path(path.name.removesuffix('-named.json')+'.lsrk')
    outcomes=json.loads(path.read_text())
    assert sorted(outcomes)==sorted(k for k,(a,b) in mutations.faults.items() if a in src.read_text())
    assert set(outcomes.values())<={'fast','fault'}
    ev['named_refresh'][str(src)]=outcomes
import audit
ev['saved_kmutate']=audit.sample()
ev['review_mutations']=audit.review_sample()
if mode!='k':
    ev['coverage']=audit.coverage(tree)
    ev['passed']=True
    ev['rung3']=dict(claimed=False, separate_command='bash check.sh full',
                     reason='No dependent in the pinned workspace. Full suite results are separate.')
out=work/'k.json' if mode=='k' else Path('evidence.json')
out.write_text(json.dumps(ev,indent=2)+'\n')
