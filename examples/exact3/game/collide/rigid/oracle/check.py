import csv
import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path
from shutil import which
here=Path.cwd()
s=Path(os.environ['S'])
game=Path(os.environ['RUST_TREE'])/'game' if 'RUST_TREE' in os.environ else None
target=Path(os.environ['CARGO_TARGET_DIR'])
laser=str(Path(which(os.environ['LASER'])).resolve())
e=dict(rust=os.environ.get('EXACT3_PIN','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
       compiler=None,
       laser_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
       host=platform.platform(),commands=[])
def run(*args,cwd=s,negative=False):
    args=list(map(str,args))
    cmd=shlex.join(args)
    directory=str(cwd)
    for key,value in [('LASER',laser),('DIR',here),('S',s),('GAME',game),('TARGET',target),('KPORT',os.environ.get('KPORT','__unset__'))]:
        if value is None: continue
        cmd=cmd.replace(str(value),'$'+key)
        directory=directory.replace(str(value),'$'+key)
    print(cmd[:144],flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    e['commands'].append(dict(command=cmd,cwd=directory,exit=result.returncode))
    if args[0]=='bash': print(result.stdout[-1400:],flush=True)
    if result.returncode and not negative:
        print(result.stdout[-3500:])
        raise SystemExit(result.returncode)
    return result.stdout
if os.environ.get('LASER_COMMIT'):
    e['compiler']=run('printenv','LASER_COMMIT').strip()
else:
    pin=Path(os.environ.get('KPORT',''))/'compiler-pin'
    if pin.exists():
        e['compiler']=run('cat',pin).strip()
    else:
        e['compiler']=run('git','rev-parse','HEAD',cwd=Path(laser).resolve().parent).strip()
assert re.fullmatch('[0-9a-f]{40}',e['compiler'])
body='\n'.join(Path(p).read_text() for p in Path('modules').read_text().split())
e['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
src=s/'rigid.lsrk'
src.write_text(body)
for t in ['native64','wasm32']:
    report=json.loads(run(laser,'verify',src,'--lean','--target='+t,'--json'))
    e[t]={k:report[k] for k in ('lean_approved_sites','lean_total_sites')}
    e[t]['residual']=report['lean_total_sites']-report['lean_approved_sites']
run(laser,'build',src,'--release','--lean','--emit-abi',s/'abi')
run('clang','-O3','-std=c11','-ffp-contract=off','-c',s/'abi/rigid.c','-o',s/'rigid.o')
if sys.argv[1:]==['build']:
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',s/'rigid.wasm')
    sys.exit()
e['rustc']=run('rustc','--version',cwd=game).strip()
assert e['rustc'].startswith('rustc 1.100.1 ')

with (here/'coverage.csv').open() as stream:
    rows=list(csv.DictReader(stream))
sources={str(f.relative_to(game.parent)):f for directory in ['src','tests','examples']
         for f in (game/'collide/rigid'/directory).rglob('*.rs')}
assert len(rows)==len(sources)==19 and {r['rust_path'] for r in rows}==set(sources)
for row in rows:
    path=sources[row['rust_path']]
    kind={'src':'src','tests':'test','examples':'example'}[path.relative_to(game/'collide/rigid').parts[0]]
    assert row['kind']==kind and row['rung']=='3',row
    assert row['status']==('replayed' if kind=='test' else 'complete'),row
    assert path.read_bytes().count(b'\n')==int(row['rust_lines']),path
    assert row['k_paths'] and all((here/f).exists() for f in row['k_paths'].split()),row
e['coverage']={'files':len(rows),'lines':sum(int(r['rust_lines']) for r in rows),
               'replayed':sum(r['status']=='replayed' for r in rows)}

pkgs=['rigid-source','core','tiles','collide']
run('cargo','build','--offline','--locked','--release',*sum([['-p','exact-game-'+p] for p in pkgs],[]),cwd=game)
def rust(name):
    dep=target/'release'
    flags=[]
    for folder in sorted(dep.glob("build/*/*/out")): flags.extend(["-L","dependency="+str(folder)])
    for p in pkgs:
        crate='exact_game_'+p.replace('-','_')
        flags+=['--extern',f'{crate}={dep}/lib{crate}.rlib']
    src=here/'oracle'/f'{name}.rs'
    if name=='vectors':
        def link(path,mod):
            return f'#[path={json.dumps(str(path),ensure_ascii=False)}] mod {mod};\n'
        paths=''.join(link(game/'collide/rigid/src'/f'{m}.rs',m) for m in ('patch','tally'))
        (s/"exact.rs").write_text((game/"collide/rigid/src/exact.rs").read_text()+"""
pub fn words(x: Dyadic)->[u64;4]{
    let n=x.m.unsigned_abs();
    [(n>>64) as u64,n as u64,x.e as u64,x.m.signum() as u64]
}""")
        paths+="mod exact;\n"
        (s/"round.rs").write_text((game/"collide/rigid/src/round.rs").read_text()+"\nuse crate::Has;")
        paths+='mod round;\n'+link(game/'collide/rigid/tests/common/script.rs','witness')
        (s/'vectors.rs').write_text(paths+'\n'+Path('oracle/private.rs').read_text()+Path('oracle/public.rs').read_text()+src.read_text())
        src=s/'vectors.rs'
    run('rustc' ,'--edition=2021','-Copt-level=3','-Coverflow-checks=yes',src,
        '-L',f'dependency={dep}/deps',*flags,'-Clink-arg='+str(s/'rigid.o'),'-Clink-arg=-lm','-o',s/name,cwd=game)
if sys.argv[1:]==['bench']:
    rust('bench')
    samples=run('python3',here/'oracle/measure.py',s/'bench')
    print(samples)
    (s/'bench.txt').write_text(samples)
    sys.exit()
from integrate import integrate,stage
from capture import capture
if sys.argv[1:]!=['quick']:
    stage(run,s,here)
    capture(run,s,here,game,target,e)
if sys.argv[1:]==['trace']:
    sys.exit()
if sys.argv[1:]==['integration']:
    integrate(run,s,here,game,e)
    sys.exit()
rust('example')
expected=run('cargo','run','--offline','--locked','--release','-q','-p','exact-game-rigid-source','--example','source_digest',cwd=game)
assert run(s/'example')==expected
e['native_example']=expected.strip()
rust('vectors')
vectors=run(s/'vectors').splitlines()
assert vectors
(s/'vectors.txt').write_text('\n'.join(vectors)+'\n')
for name in (['vectors.txt'] if sys.argv[1:]==['quick'] else ['vectors.txt','harvest.txt','cases.json']):
    assert (s/name).read_bytes()==(here/'oracle'/name).read_bytes(),f'Rust output differs from oracle/{name} (see {s/name})'
vectors=Path('oracle/harvest.txt').read_text().splitlines()+vectors
e['vectors']=len(vectors)
suite=Path('oracle/guards.lsrk').read_text()+'\n'+Path('oracle/state.lsrk').read_text()+'\n'+Path('oracle/replay.lsrk').read_text()+'\n'
groups=[vectors[i:i+64] for i in range(0,len(vectors)-1,64)]
groups[-1]=groups[-1][:(len(vectors)-1)%64 or 64]
groups.append([vectors[-1]])
for i,group in enumerate(groups):
    data=''.join('\\x%02x'%b for line in group for n in line.split() for b in int(n).to_bytes(8,'little'))
    suite+=f'pub fn test_rg_{i}() -> bool:\n\tfacets fuel\n\treturn rg_replay(b"{data}")\n'
suite+='@export_abi\npub fn rg_vectors() -> u32:\n\tfacets fuel\n'
for i in range(len(groups)):suite+=f'\tif not test_rg_{i}(): return {i+1}\n'
suite+='\tif not test_rg_guards(): return 999\n\treturn 0\n'
tests=s/'suite.lsrk'
def test(code,negative=False):
    tests.write_text(code+'\n'+suite)
    result=run(laser,'test',tests,'--json',negative=negative)
    try: return json.loads(result)
    except ValueError: print(result[:1500]);raise
r=test(body)
print(str(r)[:400],flush=True)
assert r['passed']==len(groups)+1 and r['ok']
e['groups']=len(groups)
e['arms']=r['arms']
e['three_arm_passed']=r['passed']
run(laser,'build',tests,'--release','--lean','--target=wasm32','-o',s/'suite.wasm')
run('node',here/'oracle/wasm.mjs',expected.strip())
e['wasm_example']=expected.strip()
e['wasm_passed']=len(vectors)
from runtime import exercise
e['runtime']=exercise(run,laser,s,tests,body)
if sys.argv[1:]==['quick']: sys.exit()
from concurrent.futures import ThreadPoolExecutor
from audit import audit
worker=ThreadPoolExecutor(max_workers=1)
sweep=worker.submit(audit,run,here,s,sys.argv[1:]==['wide'])
e['mutations']=[]
problems=[]
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    before,after=line.split('\t')
    assert before in body
    r=test(body.replace(before,after,1),True)
    if r.get('failed',0)==0:
        print('SURVIVED',line,flush=True)
        problems.append(line)
        continue
    e['mutations'].append([before,after,r['failed']])
tests.write_text(body+'\n'+suite)
integrate(run,s,here,game,e)
e['kmutate']=sweep.result()
worker.shutdown()
assert not problems,problems
(s/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
