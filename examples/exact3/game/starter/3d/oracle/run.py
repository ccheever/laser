"""Rebuild one port, compare the pinned oracle, then exercise the runtime adapter."""
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
oracle = root / 'oracle'
env = os.environ
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
assert mode in ('check','harvest','k-only','bench','replay')
laser = env['LASER']
e = dict(host=platform.platform(), commands=[])
rel = Path((root/'coverage.csv').read_text().splitlines()[1].split(',')[0]).parts
rel = Path(*rel[1:next(i for i,x in enumerate(rel) if x in ('examples','src','tests'))])
package = 'exact-game-'+str(rel).replace('/','-')
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target/'port'/package
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
env['CARGO_PROFILE_DEV_DEBUG']='0'
env['PORT']=str(work)
tree = Path(env.get('RUST_TREE','.')).resolve()
reference = tree/'game'/rel
env['REF']=str(reference)
env['VECTORS']=str(work/'vectors.lsrk')

def run(*cmd, cwd=work, refusal=False, baseline=False):
    cmd=list(map(str,cmd))
    label=' '.join(cmd).replace(laser,'$LASER').replace(str(root),'$ROOT').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE')
    print(label,flush=True)
    row=dict(command=label)
    e['commands'].append(row)
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    row['exit']=p.returncode
    output=p.stdout+p.stderr
    if cmd[:2]==['cargo','test']:
        for k in ('passed','failed','ignored'):
            row[k]=sum(map(int,re.findall(r'test result: .*? (\d+) '+k,output)))
        row['failures']=re.findall(r'^test (.+?) \.\.\. FAILED$',output,re.M)
        print(row)
    if refusal:
        assert p.returncode and (row.get('failures') or '"failed":' in output or 'FAIL test_' in output),output[-2000:]
    elif p.returncode:
        print(output[-4000:])
        if not baseline: raise SystemExit(p.returncode)
        row['output']=output[output.find('failures:'):][:3500].replace(str(work),'$WORK')
    return p.stdout

def test(src, name='suite', mutant=False):
    (work/(name+'.lsrk')).write_text(src)
    raw=run(laser,'test',name+'.lsrk','--json',refusal=mutant)
    data=json.loads(raw)
    assert len(data['entries'])==1 and data['entries'][0]['status']=='complete'
    if mutant:
        assert data['failed']>0 and not data['ok']
    else:
        assert data['ok'] and data['passed']>0
    e['commands'][-1].update(passed=data['passed'],failed=data['failed'])
    return data['passed']

parts=(root/'order').read_text().split()
src='\n'.join((root/p).read_text() for p in parts)
# Keep imports before declarations in the joined unit.
lines=src.splitlines(keepends=True)
src=''.join(sorted(lines,key=lambda line:not line.startswith('from "fields.lsrk"')))
# game/math selects the Rust target's operand on a signed-zero tie.
arch=run('clang','-dumpmachine').split('-')[0]
assert arch in ('x86_64','amd64','arm64','aarch64'),arch
tie='true' if arch in ('x86_64','amd64') else 'false'
src=src.replace('pub fn gm_f32(',f'const GM_RIGHT_TIE: bool={tie}\n\npub fn gm_f32(',1)
fields=root/'fields.lsrk'
shutil.copyfile(fields,work/'fields.lsrk')
e['fields']=hashlib.sha256(fields.read_bytes()).hexdigest()
saved=oracle/'vectors.lsrk'
def cursor_contract():
    # The valid endpoint is cursor 57. The next one must fail its contract.
    (work/'invalid.lsrk').write_text(src+'\n'+(oracle/'draw_contracts.lsrk').read_text())
    cmd=[laser,'run','invalid.lsrk','--entry','invalid_cursor']
    result=subprocess.run(cmd,cwd=work,capture_output=True,text=True)
    assert result.returncode==1 and 'Native(4)' in result.stderr,result.stderr[-500:]
    e['commands'].append(dict(command=' '.join(['$LASER',*cmd[1:]]),exit=result.returncode,refused=True))

cursor_contract()
if mode=='replay':
    test(src+'\n'+saved.read_text())
    sys.exit()
e['compiler']=run(laser,'--version').split('git=')[1].split()[0]
from pins import check_sweeps,check_base
e['base']=check_base(root)
if mode!='bench':
    e['sweeps']=check_sweeps(e['compiler'])
e['source']=hashlib.sha256(src.encode()).hexdigest()
(work/'port.lsrk').write_text(src)
v=json.loads(run(laser,'verify','port.lsrk','--lean','--json'))
assert v['ok'] and v['lean_certify_ok']
e['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'])
run(laser,'build','port.lsrk','--release','--lean','--emit-abi','native')
exec((oracle/'witness.py').read_text())
if mode not in ('k-only','bench'): witness_build()
run('clang','-O3','-ffp-contract=off','-c','native/port.c','-o','port.o')
run('ar','rcs','libport.a','port.o')
if mode=='check' and sys.platform=='darwin':
    if not shutil.which('xcrun') or subprocess.call(['xcrun','--find','metal'])!=0:
        mode='k-only'
        e['skipped']='No Metal compiler. Rust harvest and integration not run.'
        print(e['skipped'])
if mode!='k-only':
    assert reference.is_dir(), 'Set RUST_TREE to Exact3'
    e['rustc']=run('rustc','--version').strip()
    e['rust']=env.get('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=tree).strip()
    assert re.fullmatch('[a-f0-9]{40}',e['rust'])
    exec((oracle/'driver.py').read_text())
    if mode=='bench':
        bench()
        sys.exit()
    vectors=work/'vectors.lsrk'
    vectors.unlink(missing_ok=True)
    harvest()
    if mode=='harvest': shutil.copyfile(vectors,saved)
    assert vectors.read_bytes()==saved.read_bytes(),'Rust vectors changed'
suite=src+'\n'+saved.read_text()
e['vectors']=hashlib.sha256(saved.read_bytes()).hexdigest()
e['three_arm']=test(suite)
run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
e['wasm']=int(run('node',oracle/'wasm.js'))
assert e['wasm']==e['three_arm']
if mode!='k-only':
    changes=json.loads((oracle/'mutations.json').read_text())
    for i,(before,after) in enumerate(changes):
        assert before in src
        test(src.replace(before,after,1)+'\n'+saved.read_text(),'fault'+str(i),True)
    e['mutations']=len(changes)
    integrated()
    (root/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
print({k:v for k,v in e.items() if k!='commands'})
