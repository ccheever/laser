import os, json, shlex, sys, shutil, platform, subprocess, hashlib
import re
from pathlib import Path as P

env = os.environ
work = P(env['TMPDIR']).resolve()
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
evidence = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
def run(*cmd, reject=False, **kwargs):
    label = shlex.join(list(map(str,cmd)))
    for k in ['LASER','TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if env.get(k):
            label = label.replace(str(P(env[k]).resolve()),'$'+k).replace(env[k],'$'+k)
    print(label,flush=True)
    stage['commands'].append(label)
    p = subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,**kwargs)
    if bool(p.returncode)!=reject:
        print(p.stdout[-5000:])
        raise RuntimeError(label)
    return p.stdout

def harvest():
    tree = work/'reference'
    root = P(env['RUST_TREE'])
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    with (tree/'web/src/styles.rs').open('a') as f:
        f.write('\n#[cfg(test)]\ninclude!("harvest.rs");\n')
    shutil.copyfile('oracle/harvest.rs',tree/'web/src/harvest.rs')
    with (tree/'web/src/harvest.rs').open('a') as f:
        for form in ('FORMS','EOF_FORMS'):
            f.write(re.search(r'(?ms)^const '+form+r':.*?^\];',(root/'web/tests/dimensions.rs').read_text())[0]+'\n')
    with (tree/'web/src/keyframes.rs').open('a') as f:
        f.write('\n#[cfg(test)]\ninclude!("frames.rs");\n')
    shutil.copyfile('oracle/frames.rs',tree/'web/src/frames.rs')
    log = run('cargo' ,'test','--offline','--locked','-p','exact-static-web','--lib',
              'harvest_styles_vectors',cwd=tree,
              env=dict(env,STYLE_FRAMES=str(work/'frames.jsonl'),STYLE_OPTIONS=str(work/'options.jsonl'),STYLE_VECTORS=str(work/'vectors.jsonl'),STYLE_TABLE=str(work/'table.jsonl')))
    assert '2 passed' in log
    for name in ['vectors.jsonl','table.jsonl','options.jsonl','frames.jsonl','styles.jsonl','layout.jsonl','aux.jsonl','lengths.jsonl','fonts.jsonl','controls.jsonl']:
        data = (work/name).read_bytes()
        dest = P('oracle')/name
        if mode=='harvest':
            dest.write_bytes(data)
        assert data==dest.read_bytes(),name
        stage[name]=dict(count=len(data.splitlines()),sha256=hashlib.sha256(data).hexdigest())

def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s.encode())+'"'

def replay():
    lines = [P('oracle/validation.lsrk').read_text(),P('oracle/replay.lsrk').read_text(),P('oracle/private.lsrk').read_text()]
    import struct
    from cases import options,frames,style_cases,length_cases,projections
    lines.extend([options(),frames(),style_cases(),length_cases(),projections()])
    rows=[]
    for row in P('oracle/vectors.jsonl').read_text().split('\n')[:-1]:
        tag,s,want=json.loads(row)
        s,want=s.encode(),want.encode()
        rows.append(struct.pack('<BHH',tag,len(s),len(want))+s+want)
    for i in range(0,len(rows),48):
        data=''.join('\\x%02x'%x for x in b''.join(rows[i:i+48]))
        lines.append(f'pub fn test_web_styles_escape_{i}() -> bool:\n\tfacets fuel\n\treturn web_styles_test_batch(b"{data}")')
    return '\n'.join(lines)+'\n'

def stage_source():
    newest = max(p for p in P('../../base/snapshot').iterdir() if p.name.isdigit())
    for file in P('vendor/base').glob('*/*.lsrk'):
        assert file.read_bytes()==(newest/file.name).read_bytes()
        print(file.name,'matches snapshot',newest.name)
        shutil.copyfile(file,work/file.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    from dependencies import support
    support()
    return '\n'.join(P(p).read_text() for p in P('order').read_text().splitlines())

def verify(source):
    src=work/'webstyles.lsrk'
    src.write_text(source)
    for target in ['native64','wasm32']:
        result=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert result['ok'] and result['lean_certify_ok']
        a=result['lean_approved_sites']
        stage[target]=dict(approved=a,residual=result['lean_total_sites']-a)
    run(laser,'build',src,'--lean','--release','--emit-abi',work,'--static-lib',work/'libwebstyles.a')
    run(laser,'build',src,'--lean','--release','--target=wasm32','-o',work/'webstyles.wasm')

def test(source):
    path=work/'replay.lsrk'
    tests=replay()
    path.write_text(source+'\n'+tests)
    result=json.loads(run(laser,'test',path,'--json'))
    assert result['ok'] and result['passed']==tests.count('pub fn test_web_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'], arms=result['arms'])
    print(result,flush=True)
    if mode=='k': return
    stage['refused']=[]
    for a,b in [('&amp;', '&AMP;'),('context>2','context>3'),('b"@keyframes "','b"@keyframe "'),('kind==1 and id==111','kind==1 and id==112'),('op==5 and after==1','op==4 and after==1'),('restored[mid]==id: return -2','restored[mid]==id: return -1'),('s.len>dst.len-at','s.len>=dst.len-at')]:
        assert source.count(a)==1
        path.write_text(source.replace(a,b)+'\n'+tests)
        bad=json.loads(run(laser,'test',path,'--json',reject=True))
        assert bad['failed']>0
        stage['refused'].append(a)

stage=evidence['rung1']=dict(commands=[])
evidence['rustc']=run('rustc','--version').strip()
source=stage_source()
if mode!='harvest': verify(source)
stage=evidence['rung2']=dict(commands=[])
from bench import compare
if mode in ('check','bench','vectors'):
    stage['generated']=compare(work,mode,run)
    if mode=='bench': sys.exit(0)
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',work/'webstyles.wasm'))
if mode!='k': harvest()
if mode=='harvest': sys.exit(0)
test(source)
if mode=='check':
    from audit import audit
    audit(stage,work,['escape.lsrk','option_color.lsrk'])
if mode in ('check','vectors'):
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
