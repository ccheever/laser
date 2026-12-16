import os, json, shutil, sys, subprocess, hashlib, platform, re, tempfile
from pathlib import Path

root = Path.cwd()
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / 'defects'
tree = Path(os.environ.get("RUST_TREE", ".")).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
cargo = ['--offline', '--locked', '-p', 'exact-loop']

def run(args, cwd=root, **env):
    p = subprocess.run(args,cwd=cwd,env=dict(os.environ, **env),stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT,text=True)
    if p.returncode:
        print(p.stdout[-3500:])
        raise RuntimeError(args)
    return p.stdout

def stage():
    dst=work/'workspace'
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(tree,dst,symlinks=True,ignore=lambda src,names: {'.git','target'} if Path(src)==tree else set())
    run(['git','init','-qb','main'],dst)
    run(['git','add','-f','.'],dst)
    run(['git','-c','user.name=Oracle','-c','user.email=test@example.invalid',
         '-c','commit.gpgsign=false','commit','-qm','Pinned workspace'],dst)
    return dst

if mode=='stock':
    run(['cargo','test',*cargo,'--lib','--test','defects_census','--no-run'],stage())
    sys.exit()

def harvest():
    dst=work/'harvest'
    dst.mkdir(exist_ok=True)
    for src in tree.iterdir():
        if src.name in ('.git','target','loop'): continue
        dest=dst/src.name
        if not dest.is_symlink(): dest.symlink_to(src)
    if (dst/'loop').exists(): shutil.rmtree(dst/'loop')
    shutil.copytree(tree/'loop',dst/'loop')
    (dst/'loop/examples').mkdir(exist_ok=True)
    shutil.copy('oracle/rows.rs',dst/'loop/examples/rows.rs')
    shutil.copy("oracle/more.rs",dst/"loop/examples/more.rs")
    assert run(["cargo","run","--quiet",*cargo,"--example","more"],dst)==Path("oracle/more.jsonl").read_text()
    return run(['cargo','run','--quiet',*cargo,'--example','rows'],dst)
if mode=='capture':
    Path('oracle/rows.jsonl').write_text(harvest())
    sys.exit()

import replay, more

def compile_k(folder):
    for file in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(file,folder)
    shutil.copy('../types.lsrk',folder)
    shutil.copy("../shared/unit_catalog.lsrk",folder)
    source='\n'.join(Path(x).read_text() for x in Path('order').read_text().splitlines())
    lines=source.splitlines()
    source="\n".join([l for l in lines if l.startswith("from ")]+[l for l in lines if not l.startswith("from ")])+"\n"
    (folder/'defects.lsrk').write_text(source)
    return source

def verify(folder):
    builds={}
    for name,args in [('native',['--static-lib','libdefects.a','--emit-abi','abi']),
                      ('wasm32',['--target=wasm32','-o','defects.wasm'])]:
        cmd=['build','defects.lsrk','--release','--lean',*args,'--json']
        j=json.loads(run([laser,*cmd],folder))
        assert j['ok'] and j['verification_mode']=='lean4'
        builds[name]=dict(command='laser '+' '.join(cmd),approved=j['lean_approved'],
                          residual=j['lean_total']-j['lean_approved'])
    cmd=["build","digest.lsrk","--release","--lean","--static-lib","libdigest.a","--emit-abi","hash","--json"]
    j=json.loads(run([laser,*cmd],folder))
    assert j["ok"] and j["verification_mode"]=="lean4"
    builds["digest"]=dict(command="laser "+" ".join(cmd),approved=j["lean_approved"],residual=j["lean_total"]-j["lean_approved"])
    return builds

def test(folder,source):
    tests=list(replay.tests())+list(more.tests())
    (folder/'tests.lsrk').write_text(source+'\n'+'\n'.join(tests))
    cmd=['test','tests.lsrk','--json']
    j=json.loads(run([laser,*cmd],folder))
    assert j['ok'] and j['entry_errors']==0 and j['failed']==0 and len(j['arms'])==3
    entry,=j['entries']
    assert entry['status']=='complete' and entry['path'].endswith('tests.lsrk')
    assert all(t['status']=='passed' for t in entry['tests'])
    assert j['passed']==len(entry['tests'])==len(tests)>0
    return dict(command='laser '+' '.join(cmd),passed=j['passed'],arms=j['arms'])

def main():
    folder=work/'build'
    folder.mkdir(exist_ok=True)
    source=compile_k(folder)
    pin=os.environ.get('EXACT3_PIN')
    if (tree/'.git').exists(): pin=run(['git','rev-parse','HEAD'],tree).strip()
    assert pin
    data=dict(group='defects',exact3=pin,laser=os.environ['K_PIN'],host=platform.platform(),
              rustc=run(['rustc','--version']).strip())
    assert data['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    if mode=="fault":
        print(test(folder,source))
        return
    data["rung1"]=verify(folder)
    if mode=="adapter":
        import integration
        dst=work/"workspace"
        shutil.rmtree(dst/"loop")
        shutil.copytree(tree/"loop",dst/"loop")
        integration.suite(dst,integration.install(dst,folder))
        return
    if mode in ('bench','compare','check'):
        dst=work/'bench'
        if dst.exists(): shutil.rmtree(dst)
        dst.mkdir()
        for src in tree.iterdir():
            if src.name in ('.git','target','loop'): continue
            (dst/src.name).symlink_to(src)
        shutil.copytree(tree/'loop',dst/'loop')
        (dst/'loop/examples').mkdir(exist_ok=True)
        shutil.copy('oracle/bench.rs',dst/'loop/examples/defects_bench.rs')
        example=dst/'loop/examples/defects_bench.rs'
        body=example.read_text().replace('    for d in rows { assert_eq!', '    if std::env::args().nth(1).as_deref()==Some("compare"){ compare(rows); return; }\n    for d in rows { assert_eq!')
        ref=(tree/'loop/src/defects.rs').read_text()
        example.write_text(body+'\n'+Path('oracle/generated.rs').read_text().replace('include!("reference.rs");',ref[ref.index('fn witness('):ref.index('fn write_records(')]))
        cmd=['cargo','rustc' ,*cargo,'--release','--example','defects_bench',
             '--message-format=json','--','-L',str(folder),'-lstatic=defects']
        log=run(cmd,dst,BINDINGS=str(folder/'abi/defects.rs'))
        exe,=[x['executable'] for x in (json.loads(l) for l in log.splitlines() if l.startswith('{'))
              if x.get('executable') and x.get('target',{}).get('name')=='defects_bench']
        if mode=='bench':
            result=run([exe])
            print(result)
            Path('oracle/bench.csv').write_text(result)
            return
        generated=int(run([exe,'compare']))
        assert generated>=1000000
        data['generated']=dict(command='cargo rustc --offline --locked -p exact-loop --release --example defects_bench && defects_bench compare',per_entry=generated,entries=['misshapen','witness'])
        print(data['generated'],flush=True)
        if mode=='compare': return
    data['replay']=test(folder,source)
    assert harvest()==Path('oracle/rows.jsonl').read_text()
    data['capture']='cargo run --quiet --offline --locked -p exact-loop --example rows'
    data['wasm']={'command':'node oracle/wasm.js defects.wasm','passed':int(run(['node','oracle/wasm.js',folder/'defects.wasm']))}
    import integration
    dst=stage()
    data['stock']=integration.suite(dst,os.environ.copy())
    data['harvest']=integration.capture(dst,False)
    data['adapter']=integration.suite(dst,integration.install(dst,folder))
    assert data['stock']==data['adapter']
    data['passed']=True
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
    print(data["replay"])
main()
