import hashlib,json,os,platform,re,shlex,subprocess,sys
from pathlib import Path
from join import join
root=Path.cwd()
s=Path(os.environ['S'])
game=Path(os.environ['RUST_TREE'])/'game'
laser=os.environ['LASER']
e=dict(rust=os.environ['EXACT3_PIN'],laser=os.environ['K_PIN'],host=platform.platform(),commands=[])
def run(*args,cwd=s,negative=False,env=None):
    cmd=shlex.join(list(map(str,args)))
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True,env=env)
    for path,token in [(laser,'$LASER'),(str(s),'$S'),(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),(str(game),'$RUST_TREE/game'),(str(root),'$PWD')]:
        cmd=cmd.replace(path,token)
    e['commands'].append([cmd,p.returncode])
    if p.returncode and not negative:
        print(cmd,p.stdout[-1800:],p.stderr[-1800:])
        raise SystemExit(p.returncode)
    return p.stdout

def rust():
    output=run('cargo','build','--offline','--locked','--release','-p','exact-game-physics-2d','--message-format=json',cwd=game)
    deps={}
    for line in output.splitlines():
        item=json.loads(line)
        for file in item.get('filenames',[]):
            if file.endswith(('.rlib','.so','.dylib')):
                deps[item['target']['name']]=Path(file)
    flags=['rustc','--edition=2021','-O','-Coverflow-checks=yes']
    for folder in sorted(set(p.parent for p in deps.values())):
        flags+=['-L','dependency='+str(folder)]
    for name,path in deps.items():
        if name.startswith('exact_game_'):
            flags+=['--extern',f'{name}={path}']
    return flags

def harvest():
    tests=game/'physics/2d/tests'
    squares=re.findall(r'points\(&\[(.*?)\]\)',(tests/'topology.rs').read_text(),re.S)
    huge=re.findall(r'Vec2::new\((.*?), (.*?)\)',(tests/'durable_save.rs').read_text().split('let huge_poly =')[1].split('];')[0])
    assert len(squares)==2 and len(huge)==3
    fixtures=''.join(f'validate({str(bool(i)).lower()},&[{v}]);' for i,v in enumerate(squares))
    fixtures+='validate(false,&['+','.join(f'[{x},{y}]' for x,y in huge)+']);'
    (s/'fixtures.rs').write_text('{'+fixtures+'}')
    flags=rust()
    run(*flags,root/'oracle/vectors.rs','-o','vectors')
    return run(s/'vectors')

def suite(vectors):
    cases=[]
    for name,args,expected in vectors:
        a,chain=args
        lines=[f'var x: FixedArray[u32, {max(1,len(a))}]=fixed_new()']
        lines.extend(f'x[{i}]={v}' for i,v in enumerate(a))
        lines.append(f'return p2_validate(x: x.as_slice().take({len(a)}), chain: {str(chain).lower()})=={expected[0]}')
        cases.append(f'pub fn test_p2_{len(cases)}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(lines))
    main='@export_abi\npub fn p2_replay() -> u32:\n\tfacets fuel\n'
    main+=''.join(f'\tif not test_p2_{i}(): return {i+1}\n' for i in range(len(cases)))
    return '\n'+'\n'.join(cases)+'\n'+main+'\treturn 0\n'

def replay(code,rows,negative=False):
    (s/'suite.lsrk').write_text(code+suite(rows))
    result=json.loads(run(laser,'test','suite.lsrk','--json',negative=negative))
    assert result['failed'] if negative else result['passed']==len(rows),result
    return result
def bindings():
    run('clang','-O3','-ffp-contract=off','-c','abi/p2.c','-o','p2.o')
    run('ar','rcs','libp2.a','p2.o')
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=p2_bridge','abi/p2.rs',
        '-O','-L.','-lstatic=p2','-o','libp2_bridge.rlib')

def bench():
    from overlay import copy_source,add
    src=copy_source('bench')
    add(src/'geometry.rs','pub fn benchmark(p:&[Vec<V>]){Shapes2D::validate(p,&[]).unwrap()}')
    add(src/'lib.rs',Path('oracle/bench.rs').read_text())
    run(*rust(),src/'lib.rs','--extern','p2_bridge=libp2_bridge.rlib','-o','timed',env=dict(os.environ,CARGO_PKG_NAME='exact-game-physics-2d'))
    result=run('python3','-c','import resource,subprocess;subprocess.run(["./timed"],check=True);print("combined maxrss",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)')
    print(result)
    Path('oracle/bench.txt').write_text(platform.platform()+'\n'+result)

def main():
    code=join()
    path=Path('oracle/vectors.jsonl')
    if sys.argv[1:]==['replay']:
        replay(code,list(map(json.loads,path.read_text().splitlines())))
        return
    e['rustc']=run('rustc','--version').strip()
    (s/'p2.lsrk').write_text(code)
    e['source_sha256']=hashlib.sha256(code.encode()).hexdigest()
    for arch in ['native64','wasm32']:
        r=json.loads(run(laser,'verify','p2.lsrk','--lean','--target='+arch,'--json'))
        assert r['ok'] and r['lean_certify_ok']
        e[arch]=dict(approved=r['lean_approved_sites'],residual=r['lean_total_sites']-r['lean_approved_sites'])
    run(laser,'build','p2.lsrk','--release','--lean','--emit-abi','abi')
    bindings()
    if sys.argv[1:]==['bench']:return bench()
    text=harvest()
    if path.exists():assert text==path.read_text(),'Rust oracle changed'
    else:path.write_text(text)
    rows=list(map(json.loads,text.splitlines()))
    e['three_arm']=replay(code,rows)['passed']
    run(laser,'build','suite.lsrk','--release','--target=wasm32','--lean','-o','suite.wasm')
    run('node',root/'oracle/wasm.mjs')
    e['wasm_passed']=len(rows)
    e['mutations']={}
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        before,after,op=line.split('\t')
        assert before in code
        selected=[v for v in rows if v[0]==op]
        e['mutations'][before]=replay(code.replace(before,after,1),selected,True)['failed']
    print(e['native64'],len(rows),'vectors',e['mutations'])
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
if __name__=='__main__':main()
