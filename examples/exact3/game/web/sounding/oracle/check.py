"""Rebuild the portable library, replay Rust vectors and test the Rust boundary."""
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path as P

env = os.environ
name = 'sounding'
path = 'web/sounding' if name == 'sounding' else name
package = 'exact-game-' + path.replace('/', '-')
dependent = {'sky':'storm','sounding':'native-sound','guide':'save-check'}[name]
out = P(env['CARGO_TARGET_DIR']) / ('port-' + name)
if 'KMUTATE_ROOT' in env:
    out = out / 'mutation'
out.mkdir(exist_ok=True, parents=True)
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []
snapshot=next(parent/'base/snapshot' for parent in P.cwd().parents if (parent/'base/snapshot').is_dir())
current=max((f for f in snapshot.iterdir() if f.name.isdigit()),key=lambda f:int(f.name))
for f in P('vendor/web/vendor/base').rglob('*.lsrk'):
    copies=list(current.rglob(f.name))
    assert any(c.read_bytes()==f.read_bytes() for c in copies), f'vendored file {f} differs from {current}'
    print('Matched',f,'against base',current.name,flush=True)

def run(*args, cwd=None):
    cmd = list(map(str,args))
    line = ' '.join(cmd)
    for key in ('LASER','CARGO_TARGET_DIR','RUST_TREE'):
        if env.get(key): line = line.replace(env[key], '$'+key)
    if mode in ('cached','record','reuse') and len(sys.argv)>2:line=line.replace(sys.argv[2],'$OUT/packages.jsonl')
    commands.append(line)
    print(line[:150],flush=True)
    result = subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE)
    if result.returncode:
        print(result.stdout[-3000:])
        raise SystemExit(result.returncode)
    return result.stdout

units=['frame']
(out/'fields.lsrk').write_bytes(P('fields.lsrk').read_bytes())
files = [unit+'.lsrk' for unit in units]+P('order').read_text().split()
src = '\n'.join(P(p).read_text() for p in files)
k = out / (name+'.lsrk')
k.write_text(src)
extra=''.join(P('oracle/'+unit+'.lsrk').read_text() for unit in units)
def replay():
    suite = out/'suite.lsrk'
    suite.write_text(src+'\n'+P('oracle/vectors.lsrk').read_text()+P('oracle/private.lsrk').read_text()+'\n'+extra)
    r = json.loads(run(laser,'test',suite,'--json'))
    assert r['ok'] and r['passed'] and len(r['entries'])==1
    assert r['entries'][0]['status']=='complete' and r['entries'][0]['path']==str(suite)
    return dict(passed=r['passed'],arms=r['arms'],cases=[x['name'] for x in r['entries'][0]['tests']])
if mode=='test':
    print(replay())
    sys.exit()
game=P(env['RUST_TREE'])/'game'
native=out/('lib'+name+'.a')
build=run(laser,'build',k,'--lean','--release','--emit-abi',out/'abi','--static-lib',native)
env['BINDINGS']=str(out/'abi'/(name+'.rs'))
env['SOURCE']=str(game/path/'src/lib.rs')
if mode=='bench':
    run('python3','oracle/baseline.py',out)
    run('rustc','--edition=2021','-C','overflow-checks=yes','-O',out/'bench.rs','-L','native='+str(out),'-l','static='+name,'-o',out/'bench')
    print(run(out/'bench'),end='')
    sys.exit()
if mode=='build':
    run('python3','oracle/page.py','build')
    sys.exit()
lean=run(laser,'verify',k,'--lean')
yes,total=map(int,re.search(r'LEAN (\d+)/(\d+)',build).groups())
version=run(laser,'--version').strip()
assert env['K_PIN'] in version
evidence=dict(base_snapshot=current.name,host=platform.platform(),compiler=version,compiler_pin=env['K_PIN'],
              rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip(),
              lean=dict(approved=yes,residual=total-yes),commands=commands)
wasm=out/(name+'.wasm')
run(laser,'build',k,'--release','--lean','--target=wasm32','-o',wasm)
evidence['wasm']=run('node','oracle/wasm.cjs',wasm,name).strip()
art=out/'artifacts.jsonl'
if mode in ('cached','record','reuse'):
    art=P(sys.argv[2])
else:
    # exact-game-native needs the offline Metal compiler. Some Macs have
    # an installed secondary Xcode paired with the available asset.
    if platform.system()=='Darwin' and not env.get('EXACT_METAL_TOOLCHAIN'):
        dev=P(run('xcode-select','-p').strip())
        for app in sorted(dev.parents[2].glob('Xcode*.app')):
            settings=dict(env,DEVELOPER_DIR=str(app/'Contents/Developer'))
            probe=subprocess.run(['xcrun','--sdk','macosx','metal','--version'],env=settings,capture_output=True,text=True)
            loc=re.search('InstalledDir: (.+)',probe.stdout+probe.stderr)
            if probe.returncode==0 and loc:
                env['EXACT_METAL_TOOLCHAIN']=loc.group(1)
                env['EXACT_METAL_SDK_MACOSX']=subprocess.check_output(['xcrun','--sdk','macosx','--show-sdk-path'],env=settings,text=True).strip()
                break
    # Optimize the audio callbacks and world under the original 60 s watchdog.
    settings=[]
    for pkg,level in [('audio-player',3),('core',2),('native-sound',2),('audio',2),('session',2),('web-sounding',2),('drift',2)]:
        settings+=['--config',f'profile.dev.package."exact-game-{pkg}".opt-level={level}']
    art.write_text(run('cargo','test','--offline','--locked','--no-run','--message-format=json','-p',package,'-p','exact-game-'+dependent,*settings,cwd=game))
libs={}
dirs=set()
for row in art.read_text().splitlines():
    if not row.startswith('{'):continue
    a=json.loads(row)
    for f in a.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
        if f.endswith('.rlib'):libs[a['target']['name']]=f
args=['rustc','--edition=2021','-O','oracle/main.rs','-o',out/'reference']
for d in sorted(dirs):args+=['-L','dependency='+str(d)]
for dep in P('oracle/imports').read_text().split():args+=['--extern',dep+'='+libs[dep]]
run(*args)
vectors=run(out/'reference')
if mode=='record': P('oracle/vectors.lsrk').write_text(vectors)
assert vectors==P('oracle/vectors.lsrk').read_text(), 'Rust oracle vectors changed'
evidence['replay']=replay()
if P('oracle/grammar.rs').is_file():
    evidence['generated_cases']=int(run('python3','oracle/grammar.py',art))
    assert evidence['generated_cases']==1000000
evidence['page']=json.loads(run('python3','oracle/page.py',art))
evidence['web_sessions']=int(run('python3','oracle/exports.py',art))
assert evidence['web_sessions']==20
evidence['profiles']=run('python3','oracle/overflow.py').splitlines()
assert len(evidence['profiles'])==4
evidence['refused']=json.loads(run('python3','oracle/sidecars.py'))
for pair in P('oracle/faults').read_text().splitlines():
    before,after=pair.split(' => ')
    assert before in src
    bad=out/'bad.lsrk'
    bad.write_text(src.replace(before,after,1)+'\n'+vectors+P('oracle/private.lsrk').read_text()+'\n'+extra)
    cmd=[laser,'test',str(bad),'--json']
    commands.append('$LASER test $OUT/bad.lsrk --json')
    r=subprocess.run(cmd,capture_output=True,text=True)
    assert r.returncode==1 and json.loads(r.stdout)['failed']>0,(pair,r.stdout[:400])
    evidence['refused'].append(pair)
from hashes import verify
evidence['sweeps']=verify()
def save():
    evidence['recorded_mutations']='oracle/mutations.tsv'
    evidence['recorded_benchmark']='oracle/benchmark.csv'
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
save()
if mode not in ('cached','record'):
    report=out/'test_results.json'
    for f in [report,out/'controls.json']:
        if f.exists():f.unlink()
    try:
        print(run('python3','oracle/adapter/run.py',art))
    finally:
        if report.exists():
            evidence['test_results']=json.loads(report.read_text())
            evidence['integration']={k:v['passed'] for k,v in evidence['test_results'].items()}
        if (out/'controls.json').exists():
            evidence['controls']=json.loads((out/'controls.json').read_text())
            evidence['adapter_bypass']='refused'
        save()
    evidence['integration']=json.loads((out/'integrated.json').read_text())
    save()
print(evidence['lean'], evidence['replay'],flush=True)
