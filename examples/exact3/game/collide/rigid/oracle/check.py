import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path
here=Path.cwd()
s=Path(os.environ['S'])
game=Path(os.environ['RUST_TREE'])/'game'
target=Path(os.environ['CARGO_TARGET_DIR'])
laser=os.environ['LASER']
e=dict(rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
       compiler='dc92ac9bdf9c69cb80b57c2959c232341494323a',
       laser_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
       host=platform.platform(),commands=[])
def run(*args,cwd=s,negative=False):
    args=list(map(str,args))
    cmd=shlex.join(args)
    for key,value in [('LASER',laser),('DIR',here),('S',s),('GAME',game),('TARGET',target)]:
        cmd=cmd.replace(str(value),'$'+key)
    print(cmd[:144],flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    e['commands'].append(dict(command=cmd,exit=result.returncode))
    if result.returncode and not negative:
        print(result.stdout[-3500:])
        raise SystemExit(result.returncode)
    return result.stdout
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
if sys.argv[1:]==['build']: sys.exit()
pkgs=['rigid-source','core','tiles','collide']
run('cargo','build','--offline','--locked','--release',*sum([['-p','exact-game-'+p] for p in pkgs],[]),cwd=game)
def rust(name):
    dep=target/'release'
    flags=[]
    for folder in dep.glob("build/*/*/out"): flags.extend(["-L","dependency="+str(folder)])
    for p in pkgs:
        crate='exact_game_'+p.replace('-','_')
        flags+=['--extern',f'{crate}={dep}/lib{crate}.rlib']
    src=here/'oracle'/f'{name}.rs'
    if name=='vectors':
        paths=''.join(f'#[path="{game}/collide/rigid/src/{m}.rs"] mod {m};\n' for m in ('patch','exact','tally'))
        (s/"round.rs").write_text((game/"collide/rigid/src/round.rs").read_text()+"\nuse crate::Has;")
        paths+="mod round;\n"
        (s/'vectors.rs').write_text(paths+'\n'+Path('oracle/private.rs').read_text()+src.read_text())
        src=s/'vectors.rs'
    run('rustc' ,'--edition=2021','-Copt-level=3','-Coverflow-checks=yes',src,
        '-L',f'dependency={dep}/deps',*flags,'-Clink-arg='+str(s/'rigid.o'),'-o',s/name,cwd=game)
if sys.argv[1:]==['bench']:
    rust('bench')
    samples=run('/usr/bin/time','-l',s/'bench')
    print(samples)
    Path('oracle/bench.txt').write_text(samples)
    sys.exit()
from integrate import integrate
from capture import capture
if sys.argv[1:]==['trace']:
    capture(run,s,here,game,target,e)
    sys.exit()
if sys.argv[1:]==['integration']:
    integrate(run,s,here,game,e)
    sys.exit()
rust('vectors')
vectors=run(s/'vectors').splitlines()
assert vectors
Path('oracle/vectors.txt').write_text('\n'.join(vectors)+'\n')
e['vectors']=len(vectors)
suite=Path('oracle/replay.lsrk').read_text()+'\n'
groups=[vectors[i:i+64] for i in range(0,len(vectors),64)]
for i,group in enumerate(groups):
    data=''.join('\\x%02x'%b for line in group for n in line.split() for b in int(n).to_bytes(8,'little'))
    suite+=f'pub fn test_rg_{i}() -> bool:\n\tfacets fuel\n\treturn rg_replay(b"{data}")\n'
suite+='@export_abi\npub fn rg_vectors() -> u32:\n\tfacets fuel\n'
for i in range(len(groups)):suite+=f'\tif not test_rg_{i}(): return {i+1}\n'
suite+='\treturn 0\n'
tests=s/'suite.lsrk'
def test(code,negative=False):
    tests.write_text(code+'\n'+suite)
    result=run(laser,'test',tests,'--json',negative=negative)
    try: return json.loads(result)
    except ValueError: print(result[:1500]);raise
r=test(body)
print(str(r)[:400],flush=True)
assert r['passed']>=len(groups)
e['three_arm_passed']=r['passed']
run(laser,'build',tests,'--release','--lean','--target=wasm32','-o',s/'suite.wasm')
run('node',here/'oracle/wasm.mjs')
e['wasm_passed']=len(vectors)
e['mutations']=[]
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    before,after=line.split('\t')
    assert before in body
    r=test(body.replace(before,after,1),True)
    assert r.get('failed',0)>0,(line,str(r)[:500])
    e['mutations'].append([before,after,r['failed']])
tests.write_text(body+'\n'+suite)
integrate(run,s,here,game,e)
capture(run,s,here,game,target,e)
Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
