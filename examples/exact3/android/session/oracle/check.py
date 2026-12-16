import os,sys,platform,subprocess,json,shutil,re
from pathlib import Path
env=os.environ
work=Path(env['TMPDIR'])
laser=env['LASER']
tree=work/'workspace'
crate=tree/'android/session'
vectors=Path('oracle/vectors.tsv')
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
commands=[]

def run(*args,cwd=None):
    cmd=list(map(str,args))
    name=' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$BUILD')
    commands.append(name)
    print(name,flush=True)
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    if p.returncode:
        print(p.stdout[-4000:],p.stderr[-4000:])
        p.check_returncode()
    return p.stdout

def setup():
    rust=Path(env['RUST_TREE']).resolve()
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    shutil.copytree(rust/'android/session',crate,dirs_exist_ok=True)
    examples=crate/'examples'
    examples.mkdir(exist_ok=True)
    text=(crate/'tests/runtime_vector.rs').read_text()
    chart=text[text.index('    let valid'):text.index('    assert_eq!(scene.ops')]
    (examples/'chart.inc').write_text('{\n'+chart+'    scene\n}\n')
    shutil.copyfile('oracle/harvest.rs',examples/'harvest.rs')
    data=run('cargo','run','--offline','--locked','-p','exact-android-session','--all-features','--example','harvest',cwd=tree)
    if mode=='harvest': vectors.write_text(data)
    if not data or data!=vectors.read_text(): raise ValueError('Rust vectors changed')

def tests():
    for i,row in enumerate(vectors.read_text().splitlines()):
        kind,xs,p,want=row.split('\t')
        assert kind=='scrub'
        values=xs.split(',') if xs else []
        yield f'@export_abi\nfn test_chart_{i}() -> bool:\n\tfacets no_gc, fuel'
        yield f'\tvar a:FixedArray[u32,{max(len(values),1)}]=fixed_new()'
        for j,x in enumerate(values): yield f'\ta[{j}]={x}'
        yield f'\treturn and_scrub(xs:a.as_slice().take({len(values)}),pointer:f32_from_bits({p}))=={want}\n'

def check():
    if mode=="bench":
        from bench import bench
        return bench(run,work,laser)
    if mode!='replay': setup()
    k=work/'android_session.lsrk'
    k.write_text(Path('scrub.lsrk').read_text()+'\n'+'\n'.join(tests()))
    replay=json.loads(run(laser,'test',k,'--json'))
    assert replay['ok'] and replay['passed']>0
    if mode=='replay':return
    proof=json.loads(run(laser,'verify','scrub.lsrk','--lean','--json'))
    assert proof['ok']
    approved=proof['lean_approved_sites']
    pin=run(laser,'--version').strip()
    assert env['K_PIN'] in pin
    result=dict(exact3=env['EXACT3_PIN'],compiler=pin,rustc=run('rustc','--version').strip(),
        host=platform.platform(),commands=commands,
        rung1=dict(approved=approved,residual=proof['lean_total_sites']-approved),
        differential=dict(tests=replay['passed'],vectors=len(vectors.read_text().splitlines())))
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)

check()
