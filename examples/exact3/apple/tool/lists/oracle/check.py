from pathlib import Path
import json, os, platform, re, subprocess, sys

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'lists'
laser = os.environ['LASER']
mode = sys.argv[1:]
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
native = os.environ.copy()
if sys.platform == 'darwin':
    sdks = sorted((Path('/Library')/'Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
    if os.getenv('AT_SDKROOT') or sdks:
        native['SDKROOT'] = os.getenv('AT_SDKROOT') or str(sdks[0])

def run(args, cwd=work, env=None):
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    if p.returncode:
        print(p.stdout[-2000:], p.stderr[-3000:], flush=True)
        raise SystemExit(p.returncode)
    return p.stdout + (p.stderr if args[0] == laser else '')

def harvest():
    from helpers import bootstrap
    return bootstrap(rust,work,run)

def case(kind, args):
    if kind == 'cadence':
        times, expected = args
        body = [f'var t: FixedArray[f64,{max(1,len(times))}]=fixed_new()']
        body += [f't[{i}]={cs//100}.{cs%100:02}' for i, cs in enumerate(times)]
        body += [f'return at_lists_cadence(t.as_slice().take({len(times)}))=={expected}']
        return '\n\t'.join(body)
    from cases import render
    return '\n\t'.join(render(kind,args))

def main():
    source = '\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines())
    (work/'lists.lsrk').write_text(source)
    if mode == ['bench']:
        from bench import measure
        run([laser,'build','lists.lsrk','--lean','--release','--static-lib','liblists.a','--emit-abi','abi'],env=native)
        return measure(work,run)
    vectors = Path('oracle/vectors.jsonl')
    if mode == ['device']:
        from device import verify
        raw=harvest()
        Path('oracle/device.jsonl').write_text(''.join(line for line in raw.splitlines(True) if json.loads(line)[0] in ['tree','event']))
        return verify(work,run,laser,native)
    if mode != ['replay']:
        raw = harvest()
        if mode == ['harvest']: vectors.write_text(raw)
        if raw != vectors.read_text(): raise ValueError('changed Rust answers')
    rows = list(map(json.loads, vectors.read_text().splitlines()))
    tests = ''.join(f'\npub fn test_at_lists_{kind}_{i}() -> bool:\n\tfacets fuel\n\t{case(kind,args)}\n'
                    for i,(kind,*args) in enumerate(rows))
    (work/'tests.lsrk').write_text(source + tests)
    cmd = [laser, 'test', 'tests.lsrk', '--json']
    result = json.loads(run(cmd, env=native))
    assert result['ok'] and result['passed']==len(rows)>0 and not result['failed']
    assert [(e['path'],e['status']) for e in result['entries']]==[('tests.lsrk','complete')]
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    print(result['passed'], result['arms'], flush=True)
    if mode == ['replay']: return
    build = [laser,'build','lists.lsrk','--lean','--release','--static-lib','liblists.a','--emit-abi','abi']
    log = run(build,env=native)
    print(log[:300])
    a,n = map(int,re.search(r'(?:LEAN )?(\d+)/(\d+)',log).groups())
    version = run([laser,'--version']).strip()
    data = dict(host=platform.platform(),compiler=re.search('git=(\\w+)',version)[1],
                laser=version,exact3=os.environ['EXACT3_PIN'],rustc=run(['rustc','--version'],rust).strip(),
                rung1=dict(command=['laser',*build[1:]],approved=a,residual=n-a),
                rung2=dict(oracle='rustc --edition=2021 observations.rs with Cargo serde_json and run observations',
                           command=['laser',*cmd[1:]],passed=result['passed'],arms=result['arms'],claimed=False),
                rung3=dict(claimed=False))
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__ == '__main__':
    main()
