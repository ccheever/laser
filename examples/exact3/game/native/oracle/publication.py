"""Independent held report module. No integrated body claims for this unit."""
import hashlib,json,os,re,subprocess,sys,tempfile
from pathlib import Path
from reference import publication
from replay import joined,program

env=os.environ
laser=env['LASER']
target=Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
commands=[]
def run(*args,refused=False):
    cmd=list(map(str,args))
    desc=' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$WORK')
    commands.append(desc)
    done=subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if refused:
        if done.returncode and 'FAIL test_gn_publication_' in done.stdout:return
    elif done.returncode==0:return done.stdout
    raise RuntimeError(desc+'\n'+done.stdout)

with tempfile.TemporaryDirectory(dir=target,prefix='publication_') as tmp:
    work=Path(tmp)
    env['TMPDIR']=tmp
    src=joined(['publication'])
    k=work/'publication.lsrk'
    k.write_text(src)
    run(laser,'verify',k,'--lean','--json')
    build=json.loads(run(laser,'build',k,'--release','--lean','--json','--emit-abi',work/'abi','--static-lib',work/'libpublication.a'))
    assert build['verification_mode']=='lean4'
    run(laser,'build',k,'--release','--lean','--target=wasm32','-o',work/'publication.wasm')
    proof=dict(compiler=env['K_PIN'],rustc=run('rustc','--version').strip(),
        exact3=env.get('EXACT3_PIN') or (Path(env['KPORT'])/'exact3-pin').read_text().strip(),
        binary=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
        commands=commands,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'],
        source=hashlib.sha256(src.encode()).hexdigest(),ir=build['ir_hash'])
    print(proof,flush=True)
    if 'build' in sys.argv:sys.exit()
    reference=work/'reference.rs'
    reference.write_text(publication(Path(env['RUST_TREE'])/'game/native/src'))
    run('rustc','--edition=2021','-Coverflow-checks=yes',reference,'-o',work/'reference')
    data=run(work/'reference')
    assert data==Path('oracle/publication.vec').read_text()
    text=program(['publication'])
    suite=work/'test.lsrk'
    suite.write_text(text)
    report=run(laser,'test',suite)
    print(report,flush=True)
    good,n=map(int,re.search(r'(\d+)/(\d+) passed',report).groups())
    assert good==n==len(data.splitlines())
    faults=[
        ('rounds: 1)\n\treturn gd_finish(v: h','rounds: 2)\n\treturn gd_finish(v: h'),
        ('if (bits&0x7f800000)!=0x7f800000','if (bits&0x7f800000)==0x7f800000'),
        ('key.len>=4','key.len>4'),
        ('if entries>4096: return 4096','if entries>4096: return 4097'),
        ('r>0.0 and b>0.0','r>=0.0 and b>0.0'),
        ('(flags&24)==24','(flags&24)!=0'),
        ('if not ok: return 10','if not ok: return 7'),
    ]
    for i,(old,new) in enumerate(faults):
        print('mutating',old.splitlines()[0],flush=True)
        assert text.count(old)==1,old
        mutant=work/f'mutant{i}.lsrk'
        mutant.write_text(text.replace(old,new))
        run(laser,'test',mutant,refused=True)
    proof.update(tests=n,arms=3,mutations_refused=len(faults),mutations=faults,
                 reference='Pinned held and game/data bodies, scripted storage completions')
    Path('oracle/publication.json').write_text(json.dumps(proof,indent=2)+'\n')
