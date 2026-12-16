from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
copy = work/"exact3"
tool = copy/"apple/tool"
laser = os.environ["LASER"]
sdk = Path(os.environ["AT_SDKROOT"]) if os.environ.get("AT_SDKROOT") else None
mode = sys.argv[1:]
commands = []

def run(*args, cwd=work, env=None):
    commands.append(" ".join(map(str, args)))
    print(commands[-1], flush=True)
    p = subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if p.returncode:
        print(p.stdout[-2000:],p.stderr[-3000:])
        raise SystemExit(p.returncode)
    return p.stdout+p.stderr if args[0]==laser and args[1]=='build' else p.stdout

def prepare():
    if not copy.exists():
        shutil.copytree(tree, copy, symlinks=True, ignore=lambda d,n: {'.git','target'} if Path(d)==tree else set())
    examples = tool/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/reference.rs', examples/'at_swift.rs')

def source():
    from join import join
    return join(work)

def test_source():
    tests = []
    for line in Path('oracle/catalogue.txt').read_text().splitlines():
        mask, name = line.split()
        bits = ['true' if int(mask)&(1<<b) else 'false' for b in range(5)]
        args = ', '.join(k+': '+v for k,v in zip('vectors scene_admission native_hints typography images'.split(),bits))
        tests.append(f'''@export_abi
pub fn test_name_{mask}() -> bool:
	var dst: FixedArray[u8, 40]=fixed_new()
	let n=at_scene_catalogue({args}, edit dst: dst.as_mut_slice())
	if n!={len(name)} or not dst.as_slice().eq_at(0,b"{name}"): return false
	return at_scene_catalogue({args}, edit dst: dst.as_mut_slice().take_mut({len(name)-1}))== -{len(name)}
''')
    return '\n'.join(tests)

def faults(src):
    import mutate
    cases=mutate.tests()
    sweep=mutate.sweep(src,cases,force=mode==['mutations'])
    assert sweep['sha256']==mutate.identity(src,cases)
    expected={name for name in Path('order').read_text().splitlines() if not name.startswith('vendor/')}
    assert set(sweep['files'])==expected
    accepted=[r.split('\t')[:4] for r in Path('mutation-survivors.tsv').read_text().splitlines()[1:]]
    refused=0
    survivors=[]
    for name,entry in sweep['files'].items():
        rows=[r.split('\t') for r in entry['report'][1:]]
        assert len(rows)==(10 if '--max 10 ' in entry['command'] else 40) and any(row[5]=='refused' for row in rows)
        for row in rows:
            if row[5]=='refused':
                refused+=1
            else:
                assert row[5]=='SURVIVED',row
                survivors.append([row[i] for i in (0,1,3,4)])
    Path('oracle/mutations.json').write_text(json.dumps(sweep,indent=2)+'\n')
    return dict(files=len(expected),refused=refused,survivors=survivors,explained=sorted(survivors)==sorted(accepted),
                report='oracle/mutations.json',sha256=sweep['sha256'])

def write(evidence):
    evidence['commands']=[x.replace(laser,'laser').replace(str(here.parent),'apple/tool') for x in commands]
    (work/'progress.json').write_text(json.dumps(evidence,indent=2)+'\n')

def snapshots():
    root=Path(os.environ.get('AT_BASE_SNAPSHOTS','../../../base/snapshot'))
    latest=max((d for d in root.iterdir() if d.is_dir() and d.name.isdigit()),key=lambda d:int(d.name))
    found={}
    for f in sorted(Path('vendor/base').rglob('*.lsrk')):
        assert (latest/f.name).read_bytes()==f.read_bytes(),f'update {f} from {latest}'
        print(f,'matches base',latest.name,flush=True)
        found[str(f)]=latest.name
    assert set(found)=={p for p in Path('order').read_text().splitlines() if p.startswith('vendor/base/')}
    return found

def main():
    from verify import approvals,differential
    from adapter.install import remove
    from harvest import harvest
    import edges,integrate,study
    base=snapshots()
    if mode not in ([],['build'],['bench'],['mutations']):
        raise SystemExit('usage: ./check.sh [build|bench|mutations]')
    src=source()
    if mode==['mutations']:
        result=faults(src)
        print(result)
        return int(not result['explained'])
    version=run(laser,'--version').strip()
    evidence=dict(vendored=base,compiler_pin=re.search(r'git=(\w+)',version)[1], compiler=version,host=platform.platform())
    (work/'swift.lsrk').write_text(src)
    build=run(laser,'build','swift.lsrk','--release','--lean','--static-lib','libswiftk.a','--emit-abi','abi')
    evidence['rung1']=approvals(build)
    evidence['rung1']['bytes']=(work/'libswiftk.a').stat().st_size
    print(evidence['rung1'],flush=True)
    if mode==['build']: return
    if mode==['bench']:
        from baseline import benchmark
        return benchmark(tree,work,run)
    evidence.update(exact3_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    assert evidence['rustc'].startswith('rustc 1.100.1 ')
    assert tree!=copy.resolve() and (tree/'apple/tool/Cargo.toml').is_file()
    if copy.exists(): remove(tree,tool)
    prepare()
    rust=run('cargo','run','--offline','--locked','--quiet','-p','exact-apple-tool','--example','at_swift',cwd=copy)
    assert rust==Path('oracle/catalogue.txt').read_text()
    edge_count=edges.collect(tool,copy,run,False)
    hooks=harvest(tree,work,copy,tool,commands,False)
    evidence['reference']=dict(catalogue=len(rust.splitlines()),edges=edge_count,**hooks,
        harvested=int(re.search(r'test result: ok\. (\d+) passed',(work/'capture.log').read_text())[1]))
    write(evidence)
    evidence['rung2']=differential(work,laser,run,src,sdk)
    print(evidence['rung2'],flush=True)
    write(evidence)
    evidence['rung2']['overflow']=study.overflow(tree,work,run)
    study_results=study.exercise(tree,copy,tool,work,run,1_000_000)
    evidence['rung2']['study']=study_results
    print(study_results,flush=True)
    write(evidence)
    checks=evidence['checks']=integrate.stock(copy,work)
    write(evidence)
    try:
        checks.append(integrate.linked(tree,copy,tool,work,run))
        write(evidence)
        checks.extend(integrate.wider(copy,work))
    finally:
        remove(tree,tool)
    agreement=integrate.compare(checks)
    evidence['rung3']=dict(claimed=False,live_simulator=False,pid_one=False,agreement=agreement)
    write(evidence)
    evidence['rung2']['mutations']=faults(src)
    write(evidence)
    shutil.copyfile(work/'progress.json','evidence.json')
    return int(not all(agreement.values()) or not evidence['rung2']['mutations']['explained'])

if __name__=='__main__': sys.exit(main())
