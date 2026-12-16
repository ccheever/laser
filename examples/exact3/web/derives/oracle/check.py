"""Compare Rust bodies in the pinned source with the portable web writers."""
from pathlib import Path
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys

env = os.environ
mode = sys.argv[1]
w = Path(env['TMPDIR'])
root = Path(env.get('RUST_TREE',w/'no-rust')).resolve()
laser = env['LASER']
k = w/'webderives.lsrk'
abi = w/'webderives.rs'
data = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
stage = data['rung1'] = dict(commands=[])


def run(*args, refuse=False, **kwargs):
    cmd = list(map(str, args))
    label = ' '.join(cmd).replace(str(w), '$TMPDIR').replace(laser, '$LASER').replace(str(root), '$RUST_TREE')
    stage['commands'].append(label)
    print(label, flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != refuse:
        raise RuntimeError(p.stdout[-3000:] + p.stderr[-3000:])
    return p.stdout


def build(checkout=Path.cwd(), wasm_only=False, native_only=False):
    for f in Path('vendor/base').glob('*/*.lsrk'):
        latest = max((checkout/'../../base/snapshot').glob('[0-9]*'))
        assert f.read_bytes() == (latest/f.name).read_bytes()
        print(f.name, 'matches base', latest.name, flush=True)
        shutil.copyfile(f, w/f.name)
    shutil.copyfile(checkout/'../types.lsrk', w/'types.lsrk')
    lines = [line for f in sorted(Path('.').glob('*.lsrk')) for line in f.read_text().splitlines()]
    k.write_text('\n'.join(sorted(lines, key=lambda x: not x.startswith('from ')))+'\n')
    stage['sha256'] = hashlib.sha256(k.read_bytes()).hexdigest()
    for target, flags in [('native', ['--emit-abi', w, '--static-lib', w/'libwebderives.a']),
                          ('wasm32', ['--target=wasm32', '-o', w/'webderives.wasm'])]:
        if (wasm_only and target=='native') or (native_only and target=='wasm32'):
            continue
        log = run(laser, 'build', k, '--release', '--lean', *flags)
        a, n = map(int, re.search(r'LEAN (\d+)/(\d+)', log).groups())
        stage[target] = dict(approved=a, residual=n-a)


def harvest():
    # Keep private functions and their JS bytes verbatim. No Rust source
    # is read by the production build or the K replay.
    src = root/'web/src'
    events = (src/'events.rs').read_text().split('pub(crate) fn replace_once(', 1)[1]
    replace = 'pub(crate) fn replace_once(' + events.split('\n}', 1)[0] + '\n}'
    derive = (src/'derive.rs').read_text()
    body = derive[derive.index('pub(crate) const RUNTIME'):derive.index('fn field_view')]
    shutil.copyfile(src/'derive.js', w/'derive.js')
    code = 'mod active { pub mod events {\n'+replace+'\n}}\nmod derive {\n'+body+'\n}\n'
    import extract
    code += extract.leaf(src, w)
    code += extract.visit(root)
    code += extract.validation(derive)
    code += Path('oracle/adapter/field.rs').read_text()
    retry=Path('oracle/adapter/emit.rs').read_text().replace('fn ', 'pub(super) fn ')
    code += 'mod retry { use super::*;\n'+retry+'}\n'
    code += Path('oracle/bench.rs').read_text()+Path('oracle/generated.rs').read_text()
    (w/'oracle.rs').write_text(code + Path('oracle/harvest.rs').read_text())
    run('rustc', '--edition=2021', '-O', w/'oracle.rs', '-L', w, '-lstatic=webderives',
        '-o', w/'oracle', env=dict(env, ABI=str(abi)))
    if mode == 'bench':
        samples=run(w/'oracle', 'bench')
        Path('baseline.csv').write_text(samples)
        print(samples)
        import csv, statistics
        rows=list(csv.DictReader(samples.splitlines()))
        summary={}
        for name in ['runtime','leaf','graph','descending']:
            matched=[r for r in rows if r['workload']==name]
            assert len(matched)==9
            info=summary[name]={}
            for lang in ('k','control'):
                ratios=[int(row[lang+'_ns'])/int(row['rust_ns']) for row in matched]
                info[lang+'_over_rust']=[min(ratios),statistics.median(ratios),max(ratios)]
            for lang in ('rust','k'):
                info[lang+'_peak_rss_bytes']=[int(run('python3','-B','oracle/memory.py',w/'oracle',name+'/'+lang)) for _ in range(3)]
        Path('baseline.json').write_text(json.dumps(dict(host=data['host'],compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=data['rustc'],results=summary),indent=2)+'\n')
        return
    counts=list(map(int,run(w/'oracle','generated').split()))
    assert counts[0]>=1_000_000 and counts[1]>0 and counts[2]>0
    stage['generated']=dict(zip(('per_entry','invalid_utf8','hook_refusals'),counts))
    stage['generated']['entries']=['field','field_part','first_sensitive','project','inputs','leaf_updates_emit']
    print(stage['generated'],flush=True)
    result = run(w/'oracle')
    result+=writers(derive)
    (w/'audit.rs').write_text(extract.audit(src))
    run('rustc','--edition=2021','-O',w/'audit.rs','-o',w/'audit')
    result+=run(w/'audit')
    structures()
    path = Path('oracle/vectors.tsv')
    if mode == 'harvest':
        path.write_text(result)
    assert path.read_text() == result, 'Rust vectors changed'


def writers(derive):
    import extract
    body=Path('oracle/calls.rs').read_text()+'\n'+extract.function(derive,'field_view')+'\n'+extract.function(derive,'call')
    (w/'calls.rs').write_text(body)
    run('rustc','--edition=2021','-O',w/'calls.rs','-o',w/'calls')
    reference=run(w/'calls')
    # Keep the invocation and definition vectors independent of the K link.
    epilogue=derive[derive.index('    if !boot_ranges'):derive.index('pub(crate) fn dependencies')]
    (w/'validation_body.rs').write_text(Path('oracle/derive.rs').read_text()+epilogue)
    (w/'writers.rs').write_text(body+'\n'+Path('oracle/writers.rs').read_text())
    start=len(stage['commands'])
    run('rustc','--edition=2021','-O','--cfg','writers',w/'writers.rs','-L',w,'-lstatic=webderives',
        '-o',w/'writers',env=dict(env,ABI=str(abi)))
    counts=list(map(int,run(w/'writers','generated').split()))
    assert counts[0]>=1_000_000 and counts[1]>0
    report=dict(per_entry=counts[0],invalid_utf8=counts[1],compiler_pin=env['K_PIN'],
                rust_pin=env['EXACT3_PIN'],commands=stage['commands'][start:],
                entries=['call','definition','validation'])
    Path('oracle/writers.json').write_text(json.dumps(report,indent=2)+'\n')
    return reference


def structures():
    start=len(stage['commands'])
    run('rustc','--edition=2021','-O','oracle/structures.rs','-L',w,'-lstatic=webderives',
        '-o',w/'structures',env=dict(env,ABI=str(abi)))
    trials,steps=map(int,run(w/'structures').split())
    assert trials>=1_000_000 and steps>=trials
    report=dict(trials=trials,scheduling_steps=steps,compiler_pin=env['K_PIN'],
                rust_pin=env['EXACT3_PIN'],commands=stage['commands'][start:],
                entries=['leaf_reads','seeds','sinks','pending'])
    Path('oracle/structures.json').write_text(json.dumps(report,indent=2)+'\n')


def literal(s):
    # K byte strings take byte escapes. JSON's unicode escapes are different.
    return 'b"'+''.join(json.dumps(chr(b))[1:-1] if 32<=b<127
                         else f'\\x{b:02x}' for b in bytes.fromhex(s))+'"'


def cases():
    for i, line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        op, *args, result = line.split('\t')
        n = len(result)//2
        if result=='-':result=''
        if op == 'leaf':
            import leaf_vectors
            yield leaf_vectors.case(i, args, result, literal)
            continue
        if op in ('validation','project','call','definition','resource'):
            import visit_vectors
            yield visit_vectors.writer(i,op,args,result,literal)
            continue
        if op in ('field','graph','order','sensitive'):
            import visit_vectors
            yield visit_vectors.case(i, op, args, result, literal)
            continue
        a, b = args
        yield f"""pub fn test_web_derives_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8, {n}]=fixed_new()
	if web_derive_emit(scoped: {a}, journal: {b}, edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false
	if web_derive_emit(scoped: {a}, journal: {b}, edit dst: buf.as_mut_slice())!={n}: return false
	return buf.as_slice().eq_at(0, {literal(result)})
"""
    yield """pub fn test_web_derives_invalid() -> bool:
	var buf: FixedArray[u8, 1]=fixed_new()
	return web_derive_emit(scoped: 2, journal: 0, edit dst: buf.as_mut_slice())==-3 and web_derive_emit(scoped: 0, journal: 2, edit dst: buf.as_mut_slice())==-3
"""


def replay(negative=True):
    tests = list(cases())
    for t in Path('oracle/bounds.lsrk').read_text().split('pub fn ')[1:]:
        tests.append('pub fn '+t)
    source = k.read_text()
    path = w/'replay.lsrk'
    path.write_text(source+'\n'+'\n'.join(tests))
    r = json.loads(run(laser, 'test', path, '--pilot-fuel', '200000000', '--json'))
    print({k:v for k,v in r.items() if k!='entries'}, flush=True)
    assert r['entry_errors']==0 and len(r['entries'])==1
    entry=r['entries'][0]
    assert entry['status']=='complete' and Path(entry['path'])==path
    assert len(entry['tests'])==len(tests) and all(t['status']=='passed' for t in entry['tests'])
    stage['test_report_version']=r['test_report_version']
    assert r['ok'] and r['passed'] == len(tests)
    assert r['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    stage.update(passed=r['passed'], arms=r['arms'], refused=[])
    if not negative:return
    for old, new, group in [
        ('if scoped==1:', 'if scoped==0:', 'derives_3'),
        ('if journal==1:', 'if journal==0:', 'derives_3'),
        ('if store[at]==0:', 'if store[at]!=0:', 'derives_pending'),
        ('if roots[slot]==0:', 'if roots[slot]!=0:', 'derives_seeds'),
        ('if count!=0 and web_derives_sink_cmp', 'if false and web_derives_sink_cmp', 'derives_sink_order'),
        ('if used.at(id)==0: continue','if used.at(id)!=0: continue','derives_leaf_union'),
        ('if (flags&2)!=0: n=web_derives_changing', 'if (flags&2)==0: n=web_derives_changing', 'leaf_63'),
        ('if autocomplete==0:', 'if autocomplete==1:', 'derives_field'),
        ('if copied or not leaf', 'if not copied or not leaf', 'derives_selection'),
        ('if mode==2 and not boot:', 'if mode==2 and boot:', 'derives_validation'),
        ('b"routeTop()"','b"routeBot()"','derives_project'),
        ('b"=routeLocal("','b"=wrongLocal("','derives_definition'),
        ('while j>lo:', 'while false:', 'derives_order'),
        ('if op==43 or op==44:', 'if false:', 'derives_resource'),
        ('if not address: value=frame', 'if true: value=frame', 'derives_graph'),
        ('if not address: value=frame', 'if false: value=frame', 'derives_graph'),
        ('sensitive: 1-credential','sensitive: credential','derives_sensitive'),
        ('if prop>=2:', 'if prop>2:', 'derives_sensitive'),
        ('if src==clean:', 'if src!=clean:', 'derives_graph'),
    ]:
        assert source.count(old) == 1
        path.write_text(source.replace(old, new)+'\n'+'\n'.join(t for t in tests if 'test_web_'+group in t))
        result = json.loads(run(laser, 'test', path, '--pilot-fuel', '200000000', '--json', refuse=True))
        assert result['failed'] > 0 and result['entry_errors']==0
        assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
        if old=='sensitive: 1-credential':
            failures=[t['name'] for t in result['entries'][0]['tests'] if t['status']=='failed']
            assert len(failures)>=3,failures
            stage['sensitivity_controls']=failures
        stage['refused'].append(old)


def mutations():
    run('python3','-B','oracle/mutate.py','25',env=dict(env,DERIVES_ROOT=str(Path.cwd())))
    import csv
    with open('mutation-results.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert {r['file'] for r in rows}=={p.name for p in Path('.').glob('*.lsrk')}
    equivalents=set()
    report=Path('mutation-survivors.tsv')
    if report.exists():
        with report.open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                assert row['reason'].strip()
                equivalents.add(tuple(row[k] for k in ('file','line','was','became','source')))
    kept=[r for r in rows if r['result']!='refused']
    for r in kept:
        assert r['result']=='SURVIVED' and tuple(r[k] for k in ('file','line','was','became','source')) in equivalents,r
    stage.update(kmutate=dict(refused=len(rows)-len(kept),equivalent=len(kept),
                              report='mutation-results.tsv',equivalences=report.name))


def joined():
    import join
    path=join.combined(w)
    stage["sha256"]=hashlib.sha256(path.read_bytes()).hexdigest()
    for name,flags in [('native',['--emit-abi',path.parent,'--static-lib',path.parent/'libwebjoined.a']),
                       ('wasm32',['--target=wasm32','-o',path.with_suffix('.wasm')])]:
        log=run(laser,'build',path,'--release','--lean',*flags)
        a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[name]=dict(approved=a,residual=n-a)
    stage['wasm_calls']=int(run('node','oracle/wasm.mjs',path.with_suffix('.wasm')))
    stage['shared_calls']=json.loads(run('node','oracle/linked.mjs',path.with_suffix('.wasm')))


def shared_trials():
    lib=w/'combined'
    run('rustc','--edition=2021','-O','oracle/shared.rs','-L',lib,'-lstatic=webjoined',
        '-o',w/'shared-test',env=dict(env,JOINED_ABI=str(lib/'webjoined.rs')))
    missing,literal,dynamic,short=map(int,run(w/'shared-test').split())
    assert missing+literal+dynamic==1_000_000 and min(missing,literal,dynamic,short)>0
    stage['shared_generated']=dict(missing=missing,literal=literal,dynamic=dynamic,short_frames=short,
        per_entry=1_000_000,entries=['property','handler','frames','resources','children'])


def main():
    global stage
    assert mode in ('k','harvest','check','bench','replay','mutate','publication')
    if mode=='mutate':
        mutations()
        return
    build()
    if mode=='publication':
        joined()
        import integrate,compare,publication
        integrate.install()
        compare.collect('stock-pages')
        compare.collect('linked-pages')
        compare.verify()
        publication.main()
        return
    stage = data['rung2'] = dict(commands=[])
    if mode != 'k':
        data['rustc'] = run('rustc', '--version').strip()
        assert data['rustc'].split()[1] == env['RUSTUP_TOOLCHAIN']
        harvest()
    if mode in ('bench','harvest'):
        return
    import refusal
    stage["refusal_calls"]=refusal.exercise(w,run)
    replay()
    stage['wasm_calls']=int(run('node','oracle/wasm.mjs',w/'webderives.wasm'))
    from collections import Counter
    stage['vectors']=dict(Counter(row.split('\t')[0] for row in Path('oracle/vectors.tsv').read_text().splitlines()))
    stage['wasm_bypasses_refused']=json.loads(run('node','oracle/wasm.mjs',w/'webderives.wasm','skip'))
    assert set(stage['wasm_bypasses_refused'])==set(re.findall(r'(?m)^pub fn (web_\w+)',k.read_text()))
    if mode=='k':
        stage=data['joined']=dict(commands=[])
        joined()
        Path('oracle/k-replay.json').write_text(json.dumps(data,indent=2)+'\n')
        return
    mutations()
    stage=data['joined']=dict(commands=[])
    joined()
    shared_trials()
    failures=[]
    if mode=='check':
        (w/'stages.json').write_text(json.dumps(data,indent=2)+'\n')
        import integrate,results,compare,stock_vectors,bypass
        for name in ('results.json','full.json','stock.json'):
            (w/name).unlink(missing_ok=True)
        data['rung2']['stock_crate']=stock_vectors.collect()
        integrate.install()
        result=integrate.suite()
        if not result['focused']['exit']:
            data['native_bypasses']=bypass.verify(result)
            compare.collect('stock-pages')
            compare.collect('linked-pages')
            data['publications']=compare.verify()
            integrate.full_web()
            if result['dependent']['exit']:integrate.control()
        data['rung3']=results.collect(w)
        failures=results.verify(data['rung3'])
        data['comparison']=results.compare_failures(data['rung3'])
    Path('evidence.json').write_text(json.dumps(data, indent=2)+'\n')
    if failures:raise SystemExit('Failed Cargo runs: '+', '.join(failures))


if __name__ == '__main__': main()
