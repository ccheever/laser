import os, pathlib, json, platform, shutil, subprocess, sys, re
P=pathlib.Path
env=os.environ
root=P.cwd()
work=P(env['CARGO_TARGET_DIR']).resolve()/'hosted'
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
laser=env['LASER']
def run(*args,cwd=work,log=None):
    print(*args,flush=True)
    child=env.copy()
    if args[0]==laser and platform.system()=='Darwin':
        sdk=sorted(P('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
        if sdk:child['SDKROOT']=str(sdk[0])
    p=subprocess.run(args,cwd=cwd,env=child,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if log: (work/log).write_text(p.stdout)
    if p.returncode: print(p.stdout[-5000:]);p.check_returncode()
    return p.stdout
def workspace(name):
    tree=P(env['RUST_TREE']).resolve()
    dst=work/name
    dst.mkdir(exist_ok=True)
    for x in tree.iterdir():
        if x.name not in ('game','.git','target') and not (dst/x.name).is_symlink():
            (dst/x.name).symlink_to(x)
    game=dst/'game'
    if game.exists():shutil.rmtree(game)
    shutil.copytree(tree/'game',game,ignore=shutil.ignore_patterns('target','.git'),symlinks=True)
    return game
def harvest():
    game=workspace('stock')
    examples=game/'hosted/src/bin'
    examples.mkdir(exist_ok=True,parents=True)
    shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
    return run('cargo','run','--offline','--locked','--quiet','--features','dev-observer','-p','exact-game-hosted','--bin','vectors',cwd=game,log='oracle.log')
def replay(rows):
    lines=['pub fn test_hw_ring() -> bool:', '\tfacets fuel','\tvar log: FixedArray[u64, 3]=fixed_new()']
    for row in rows.splitlines():
        kind,n,size,total,lost=row.split()
        if n=='0': lines.append('\tif hw_timing(edit log: log.as_mut_slice(), clear: true)!=2: return false')
        else:
            lines.extend([f'\tfor i in 0..<{n}:','\t\tlet before=log[2]','\t\tlet evict=hw_timing(edit log: log.as_mut_slice(), clear: false)','\t\tif as_u64(evict)!=log[2]-before: return false'])
        lines.append(f'\tif log[0]!={size} or log[1]!={total} or log[2]!={lost}: return false')
    return '\n'.join(lines+['\treturn true',''])
def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'check'
    data=P('oracle/vectors.txt')
    if mode!='k':
        raw=harvest()
        if mode=='record':data.write_text(raw)
        assert raw==data.read_text(),'oracle changed'
    rows=data.read_text()
    from join import join
    code=join()
    (work/'hosted.lsrk').write_text(code)
    (work/'suite.lsrk').write_text(code+'\n'+replay(rows)+P('oracle/edge.lsrk').read_text())
    test=run(laser,'test','suite.lsrk',log='test.log')
    print(test[-500:])
    if mode=='k':return
    verify=run(laser,'verify','hosted.lsrk','--lean','--json',log='verify.json')
    print(verify[:500])
    build=run(laser,'build','hosted.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libhosted.a',log='native.log')
    print(build[:400])
    if mode=='bench':
        game=work/'stock/game'
        shutil.copyfile('oracle/bench.rs',game/'hosted/src/bin/bench.rs')
        env['HW_ABI']=str(work/'abi/hosted.rs')
        (game/'hosted/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(work)+'");}')
        bench=run('cargo','run','--offline','--locked','--quiet','--release','--features','dev-observer','-p','exact-game-hosted','--bin','bench',cwd=game,log='bench.log')
        print(bench)
        return
    from mutate import refuse
    if platform.system()=='Darwin':
        sdk=sorted(P('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
        if sdk:env['SDKROOT']=str(sdk[0])
    killed=refuse(laser,work,code,replay(rows)+P('oracle/edge.lsrk').read_text(),[('>=HW_MAX_TIMING_SAMPLES','>HW_MAX_TIMING_SAMPLES')])
    evidence=dict(mutations=killed,rust=env['EXACT3_PIN'],compiler=env['K_PIN'],rustc=run('rustc','--version').strip(),host=platform.platform(),
        lean=re.search(r'\d+/\d+ CheckIr sites approved by Lean, \d+ residual',build).group(),commands=['cargo run --offline --locked --quiet --features dev-observer -p exact-game-hosted --bin vectors','laser test suite.lsrk','laser verify hosted.lsrk --lean --json','laser build hosted.lsrk --release --lean --emit-abi abi --static-lib libhosted.a'],tests=test.splitlines()[-3:],vectors=len(rows.splitlines()))
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__':main()
