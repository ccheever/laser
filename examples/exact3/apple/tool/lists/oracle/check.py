from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'lists'
laser = os.environ['LASER']
mode = sys.argv[1:]
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
native = os.environ.copy()
if os.getenv("AT_SDKROOT"):
    native["SDKROOT"] = os.environ["AT_SDKROOT"]
elif sys.platform == "darwin" and shutil.which("pkgutil"):
    files = subprocess.run(["pkgutil","--files","com.apple.pkg.CLTools_Executables"],
                           capture_output=True,text=True).stdout.splitlines()
    for directory in files:
        if directory.endswith("/CommandLineTools"):
            sdks=sorted((Path(Path(sys.executable).anchor,directory,"SDKs")).glob("MacOSX26*.sdk"))
            if sdks: native["SDKROOT"]=str(sdks[0])
            break

def run(args, cwd=work, env=None):
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    if p.returncode:
        print(p.stdout[:1600],p.stdout[-400:], p.stderr[-3000:], flush=True)
        raise SystemExit(p.returncode)
    return p.stdout + (p.stderr if args[0] == laser else '')

def case(kind, args):
    if kind == 'cadence':
        times, expected = args
        body = [f'var t: FixedArray[f64,{max(1,len(times))}]=fixed_new()']
        body += [f't[{i}]={cs//100}.{cs%100:02}' for i, cs in enumerate(times)]
        body += [f'return at_lists_cadence(t.as_slice().take({len(times)}))=={expected}']
        return '\n\t'.join(body)
    from cases import render
    return '\n\t'.join(render(kind,args))

def build(args):
    log=run([laser,'build',*args],env=native)
    summary=re.search(r'(\d+)/(\d+) CheckIr sites approved',log) or re.search(r'LEAN (\d+)/(\d+)',log)
    if not summary: raise ValueError(log[:500])
    approved,total=map(int,summary.groups())
    print(args[0],approved,total-approved,'approved and residual',flush=True)
    return dict(command=['laser','build',*args],approved=approved,residual=total-approved)

def replay(source,rows,extra=''):
    tests=''.join(f'\npub fn test_at_lists_{kind}_{i}() -> bool:\n\tfacets fuel\n\t{case(kind,args)}\n'
                  for i,(kind,*args) in enumerate(rows))+extra
    (work/'tests.lsrk').write_text(source+tests)
    command=[laser,'test','tests.lsrk','--json','--pilot-fuel','200000000']
    result=json.loads(run(command,env=native))
    assert result['ok'] and result['passed']==tests.count('pub fn test_')>0 and not result['failed']
    assert [(e['path'],e['status']) for e in result['entries']]==[('tests.lsrk','complete')]
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    print(result['passed'],result['arms'],flush=True)
    data=dict(command=['laser',*command[1:]],passed=result['passed'],arms=result['arms'])
    if mode==['replay']: return data
    portable=tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'portable.lsrk').write_text(source+portable)
    wasm=build(['portable.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm'])
    raw=run(['node',str(root/'oracle/wasm.js'),str(result['passed'])])
    print(raw.strip(),flush=True)
    data['wasm']=dict(build=wasm,command='node oracle/wasm.js <count>',passed=int(raw.split()[0]))
    return data

def main():
    import hashlib
    from collections import Counter
    import integration,device,seeds,patches,generate,anchors,providers
    from adapter import compile as compile_adapter
    action=mode[0] if mode else 'all'
    assert action in ('build','replay','bench','core','all','differential','integration','harvest','device','providers','survey','faults','reference')
    source='\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines())
    (work/'lists.lsrk').write_text(source)
    vectors=Path('oracle/vectors.jsonl')
    extra=''.join(f.read_text() for f in sorted(Path('oracle').glob('*_misuse.lsrk')))
    rows=list(map(json.loads,vectors.read_text().splitlines()))
    if action=='survey':
        print(run([sys.executable,'-B','oracle/survey.py'],root))
        return
    if action=='replay': return replay(source,rows,extra)
    if action=='device': return device.verify(work,run,laser,native)
    if action=='faults': return seeds.verify(source,rows,case,build,run,work,root)
    if action=='providers':
        tree,env=integration.setup(rust,work)
        return providers.verify(tree,env,work,run,laser,native)
    if action=='integration':
        tree,env=integration.setup(rust,work)
        result=integration.linked(rust,work,tree,env,laser,native,run)
        integration.require_success(result)
        return
    archive=build(['lists.lsrk','--lean','--release','--static-lib','liblists.a','--emit-abi','abi'])
    if action=='build': return
    if action=='bench':
        from bench import measure
        return measure(work,run)
    version=run([laser,'--version']).strip()
    data=dict(host=platform.platform(),compiler=re.search(r'git=(\w+)',version)[1],
              laser=version,exact3=os.environ['EXACT3_PIN'],rustc=run(['rustc','--version'],rust).strip(),
              sha256=hashlib.sha256(source.encode()).hexdigest(),rung1=archive,rung3=dict(claimed=False))
    if action in ('all','differential','harvest','reference'):
        tree,env=integration.setup(rust,work)
        output,cmd=integration.cargo_reference(rust,tree,env,run)
        for path,is_device in [(vectors,False),(Path('oracle/device.jsonl'),True)]:
            raw=''.join(line for line in output.splitlines(True) if (json.loads(line)[0] in ('tree','event'))==is_device)
            if action=='harvest': path.write_text(raw)
            if raw!=path.read_text():
                (work/path.name).write_text(raw)
                raise ValueError('changed Rust answers in '+str(path))
        data['oracle']=dict(command=cmd,rustflags=integration.FLAGS,rows=len(output.splitlines()))
        print(data['oracle'],flush=True)
        if action=='reference': return
        rows=list(map(json.loads,vectors.read_text().splitlines()))
    result=replay(source,rows,extra)
    result.update(claimed=False,vectors=Counter(r[0] for r in rows),misuse=extra.count('pub fn test_'))
    result['faults']=seeds.verify(source,rows,case,build,run,work,root)
    data['rung2']=result
    if action=='core':
        (work/'core.json').write_text(json.dumps(data,indent=2)+'\n')
        return
    result['generated']=generate.check(rust,work,run)
    result['patches']=patches.check(rust,work,run,laser,native)
    result['anchors']=anchors.check(rust,work,run,laser,native)
    result['devices']=device.verify(work,run,laser,native)
    result['providers']=providers.verify(tree,env,work,run,laser,native)
    report=run([sys.executable,'-B','oracle/survey.py'],root)
    result['kmutate']=dict(command='./check.sh survey',refused=int(report.splitlines()[-1]))
    result.update(claimed=True,scope='Only the private observations listed in coverage.csv')
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
    if action=='all':
        captures,command=integration.engine_capture(tree,env,run)
        trace=Path('oracle/engine.jsonl')
        observed=''.join(json.dumps(x,ensure_ascii=False)+'\n' for x in captures)
        if not trace.is_file(): trace.write_text(observed)
        if observed!=trace.read_text(): raise ValueError('changed engine capture')
        result['engine']=dict(plan='Separate contract::compile experiment. Stock compile_path fails app-manifest.',command=command,calls=len(captures),check=replay(Path('engine.lsrk').read_text(),captures))
        Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
        data['compile_only']=compile_adapter.check(work,tree,env,integration.CARGO,captures)
        Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
        linked=integration.linked(rust,work,tree,env,laser,native,run)
        data['rung3']=linked
        Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
        integration.require_success(linked)
        if data['compile_only'].get('status'):
            raise SystemExit('Private compile harness failed. See evidence.json.')

if __name__=='__main__':
    main()
