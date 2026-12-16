import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
commands = []
native = os.environ.copy()
if sys.platform == 'darwin':
    sdk=Path(subprocess.check_output(['xcrun','--sdk','macosx','--show-sdk-path'],text=True).strip())
    sdks=sorted(sdk.parent.glob('MacOSX26*.sdk'))
    if sdks:
        native['SDKROOT'] = str(sdks[-1].resolve())


def run(args, cwd=work, env=None, expected=0):
    print('Running', *args, flush=True)
    commands.append(' '.join(map(str, args)).replace(str(work), '$WORK').replace(laser, 'laser').replace(str(work.parent), '$CARGO_TARGET_DIR'))
    proc = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE)
    if proc.returncode!=expected:
        print(proc.stdout[:1500],proc.stderr[-2500:])
        raise RuntimeError(f'{args[0]} exited {proc.returncode}')
    return proc.stdout if proc.stdout else proc.stderr


def join():
    snapshots = Path('../../../base/snapshot')
    for path in Path('vendor/base').glob('*/*.lsrk'):
        original = max(snapshots.iterdir()) / path.name
        if original.read_bytes() != path.read_bytes():
            raise RuntimeError(f'stale {path}, expected {original}')
        print('Matched', original)
    shutil.copy('../types.lsrk', work)
    shutil.copy('vendor/canvas/fields.lsrk', work)
    sys.path.insert(0,str(root.parent/'oracle'))
    from projections import selected
    sys.path.pop(0)
    sources=[]
    for p in Path('order').read_text().splitlines():
        src=Path(p).read_text()
        if p=='num_rows.lsrk':
            records=Path('vendor/num/records.lsrk').read_text()
            assert records.endswith(src.split('\n',1)[1])
            sources.append(records)
            src=Path('vendor/num/decimal.lsrk').read_text()
        if p=='../vendor/plan/types.lsrk':
            src=selected(src,'PLAN_NONE PlanCode plan_code_fit')
        if p=='../vendor/plan/code/unsettled.lsrk':
            src=selected(src,'PLAN_CODE_BAD_ROW plan_unsettled_body plan_code_derive plan_code_alias plan_code_next_alias plan_read_code')
        sources.append(src)
    lines = '\n'.join(sources).splitlines()
    lines = [s for s in lines if not s.startswith('from "') or 'AtCanvasProduct' in s or 'canvas_Frame' in s]
    lines.sort(key=lambda s: not s.startswith('from "'))
    source = '\n'.join(lines) + '\n'
    (work/'canvas.lsrk').write_text(source)
    return source


from cases import cases


def verify(source):
    log = run([laser, 'build', 'canvas.lsrk', '--release', '--lean', '--static-lib',
               'libcanvas.a', '--emit-abi', 'abi'], env=native)
    print(log[-550:])
    a, n = map(int, re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved by Lean|\))', log).groups())
    return dict(approved=a, residual=n-a, sha256=hashlib.sha256(source.encode()).hexdigest())


def test(source, vectors):
    body = cases(vectors, json.loads(Path("oracle/products.json").read_text()))
    body += Path("oracle/private.lsrk").read_text()
    (work/'tests.lsrk').write_text(source + body)
    log = run([laser, 'test', 'tests.lsrk', '--json', '--pilot-fuel', '200000000'], env=native)
    report = json.loads(log)
    assert report['ok'] and report['passed']==body.count('pub fn test_')
    assert [(e['path'],e['status']) for e in report['entries']] == [('tests.lsrk','complete')]
    return report['passed']


def wasm(source, vectors):
    body = cases(vectors, json.loads(Path("oracle/products.json").read_text()))
    body += Path("oracle/private.lsrk").read_text()
    body = body.replace('pub fn test_at_canvas_', '@export_abi\npub fn test_at_canvas_')
    (work/'wasm.lsrk').write_text(source+body)
    log = run([laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',
               '--wasm-ld-arg','-zstack-size=2097152','-o','canvas.wasm'])
    print(log[-300:])
    shutil.copy('oracle/wasm.js',work)
    count=int(run(['node','wasm.js']))
    assert count==body.count('pub fn test_at_canvas_')
    a,n=map(int,re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved by Lean|\))',log).groups())
    return count,dict(approved=a,residual=n-a)


def implementations():
    return [name for name in Path('order').read_text().splitlines()
            if '/' not in name and name!='num_rows.lsrk']


def mutation_receipts():
    samples={}
    for name in implementations():
        path=Path('oracle')/(name+'.json')
        receipt=json.loads(path.read_text())
        assert receipt['compiler_pin']==os.environ['K_PIN']
        if (work/'tests.lsrk').exists():
            assert receipt['replay']==hashlib.sha256((work/'tests.lsrk').read_bytes()).hexdigest(), name
        assert receipt['sha256']==hashlib.sha256(Path(name).read_bytes()).hexdigest(), name
        rows=receipt['rows'][1:]
        assert len(rows)==receipt['limit'] and all(row.split('\t')[5]=='refused' for row in rows)
        samples[name]=len(rows)
    return dict(command='./check.sh mutate',seed=17,refused=samples)


def main():
    if mode=='remaining':
        from remaining import remaining
        if not remaining(work):
            raise SystemExit('Other target failures retained in remaining.json')
        return
    if mode=='host':
        from host import host
        return host(work)
    if mode not in ('build','check','differential','integration','bench','compare','replay',
                    'wasm','seeds','mutate','harvest'):
        raise SystemExit(f'unknown check mode {mode}')
    source = join()
    if mode in ('replay','wasm','seeds','mutate'):
        from seeds import exercise
        vectors = [(n,bytes.fromhex(i),bytes.fromhex(o)) for n,i,o in json.loads(Path('oracle/vectors.json').read_text())]
        if mode=='seeds':
            result=exercise(source,cases(vectors,json.loads(Path('oracle/products.json').read_text())),work,laser,run,native)
            print(result)
        elif mode=='mutate':
            from mutate import survey
            test(source,vectors)
            survey(implementations(),3)
            mutation_receipts()
        elif mode=='replay':
            print(test(source,vectors))
        else:
            print(wasm(source,vectors))
        return
    lean = verify(source)
    if mode=='integration':
        results=json.loads(Path('evidence.json').read_text())
        assert results['lean']==lean and results['compiler_pin']==os.environ['K_PIN']
        assert results['rust_pin']==os.environ['EXACT3_PIN']
        results['commands']+=commands
        commands.clear()
        commands.extend(results['commands'])
        results['commands']=commands
        integrated(results)
        return
    if mode == 'build':
        return
    from harvest import harvest, reference
    if mode in ('bench','compare','check','differential'):
        args = reference(rust, root, work, run)
        shutil.copy('oracle/adapter/commands.rs',work)
        shutil.copy('oracle/compare.rs',work)
        run(args+['compare.rs','-L.','-lstatic=canvas','-o','compare'])
        result = run(['./compare',mode])
        print(result)
        if mode in ('bench','compare'):
            if mode == 'bench':
                Path('benchmark.csv').write_text(result)
            return
        comparisons = int(result)
        assert comparisons >= 1000000
    vectors = harvest(rust, root, work, run)
    rows = [[name, data.hex(), value.hex()] for name,data,value in vectors]
    fixture = Path('oracle/vectors.json')
    if mode == 'harvest':
        fixture.write_text(json.dumps(rows, indent=1)+'\n')
        return
    assert rows == json.loads(fixture.read_text())
    from streams import streams
    from shims import shims
    from seeds import exercise
    run(['rustc','-O',str(root/'oracle/escape_table.rs'),'-o','escape_table'])
    assert run(['./escape_table'])==Path('vendor/canvas/escape_table.lsrk').read_text()
    assert shims(rust,root,work,run)==json.loads(Path('oracle/shims.json').read_text())
    data=json.loads(Path('oracle/products.json').read_text())
    assert data['header'].encode()==vectors[0][2]
    rust_streams=streams(work,rust,run)
    assert rust_streams>=1000000
    body=cases(vectors,data)
    tests=test(source,vectors)
    wasm_tests,wasm_lean=wasm(source,vectors)
    assert tests==wasm_tests
    mutations=exercise(source,body,work,laser,run,native)
    results = dict(compiler_pin=os.environ['K_PIN'], rust_pin=os.environ['EXACT3_PIN'],
                   rustc=run(['rustc','--version']).strip(), host=platform.platform(),
                   lean=lean, generated_recordings=comparisons, generated_cargo_streams=rust_streams,
                   recorded_and_header=len(rows),plan_count=len(data['plans']),
                   native_tests=tests, wasm_tests=wasm_tests, wasm_lean_with_tests=wasm_lean, differential=body.count('pub fn test_'),
                   negative_controls=mutations,
                   commands=commands)
    save(results)
    if mode=='check':
        integrated(results)


def save(results):
    results['sampled_mutations']=mutation_receipts()
    Path('evidence.json').write_text(json.dumps(results,indent=2).replace(str(root),'$CANVAS')+'\n')


def integrated(results):
    from products import products, probe
    from adapter.overlay import install
    from integration import integrate
    actual=products(rust,root,work,run)
    assert actual==json.loads(Path('oracle/products.json').read_text())
    assert actual==probe(install(work,rust,root),root,work,run,'adapted')
    assert (work/'reference-staging.json').read_bytes()==(work/'adapted-staging.json').read_bytes()
    results['linked_oracle']=dict(recording_and_header=117,plans=len(actual['plans']),
        flags=len(actual['flags']),archives=len(actual['archives']),shim_files=12,host_refusals=3)
    save(results)
    record=integrate()
    results['integration']=record
    save(results)
    if record['commands'][-1]['exit'] and record['commands'][-1]['suites']:
        from remaining import remaining
        remaining(work)
    if mode=='check' and os.environ.get('CANVAS_XCODE') and len(record['commands'])>=4:
        from host import host
        host(work)
    if any(row['exit'] or not row['suites'] for row in record['commands']):
        raise SystemExit('Integrated suite failures retained in evidence.json')


if __name__ == '__main__':
    main()
