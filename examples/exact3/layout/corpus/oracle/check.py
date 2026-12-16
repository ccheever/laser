"""Rebuild and replay the corpus port using only the supplied tools and trees."""
import csv
import hashlib
import json
import lzma
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

sys.modules.setdefault('check', sys.modules[__name__])
OUT = Path(os.environ['TMPDIR']).resolve()
LASER = os.environ['LASER']
RUST = Path(os.environ.get('RUST_TREE', '.')).resolve()
SRC = RUST / 'layout/corpus/src'
# Apple ld can read the SDK's arm64e.x1 stubs. The installed lld cannot.
if sys.platform == 'darwin':
    tools = OUT / 'bin'
    tools.mkdir(exist_ok=True)
    cc = tools / 'clang'
    cc.write_text(f"""#!{sys.executable}
import os, sys
cc={shutil.which('clang')!r}
os.execv(cc, [cc]+[a for a in sys.argv[1:] if a != '-fuse-ld=lld'])
""")
    cc.chmod(0o755)
    os.environ['PATH']=str(tools)+os.pathsep+os.environ['PATH']
COMMANDS = []
SOURCES = ['vendor/base/fields.lsrk','vendor/base/cursor.lsrk','vendor/base/number.lsrk','shared.lsrk','shared/properties.lsrk','shared/cases.lsrk','shared/keys.lsrk','frames/geometry.lsrk','vendor/base/text.lsrk','vendor/base/radix.lsrk','vendor/base/pull.lsrk','frames/ranges.lsrk','frames/box_page.lsrk','frames/scroll_hosts.lsrk']


def run(*args, env=None, cwd=None, failure=False):
    args = list(map(str, args))
    label = ' '.join(args).replace(LASER, 'laser').replace(str(OUT), '$TMPDIR').replace(str(RUST), '$RUST_TREE').replace(os.environ['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR')
    COMMANDS.append(label)
    print(label, flush=True)
    result = subprocess.run(args, env={**os.environ, **(env or {})}, cwd=cwd,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if failure is None:
        return result.returncode, result.stdout
    if bool(result.returncode) != failure:
        log=result.stdout.decode(errors='replace')
        print(log if len(log)<3000 else log[:1300]+'\n...\n'+log[-1650:])
        raise RuntimeError(label)
    return result.stdout


def join(paths):
    # Copied producers can use either K indentation convention. Normalize
    # only leading whitespace in the disposable translation unit.
    def module(path):
        text=re.sub('^from .*$', '', Path(path).read_text(), flags=re.M)
        # A public sibling lending an arena is internal to the graph.
        # A joined entry would instead export the borrowed arena to Wasm.
        if Path(path).parent == Path('shared'):
            text=re.sub('^pub fn ', 'fn ', text, flags=re.M)
        return re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),text,flags=re.M)
    return '\n'.join(map(module,paths))


def layout():
    # Select the two existing layout/api functions and their exact declarations.
    shared=Path("vendor/layout/api/shared.lsrk").read_text()
    constants=re.findall(r"^const LA_(?:OVERFLOW|DISPLAY)_.*$",shared,re.M)
    pair=shared.split('record LaIndexPair:',1)[1].split('\n\n',1)[0]
    scroll=Path("vendor/layout/api/views/scroll.lsrk").read_text().split('record LaScrollStyle:',1)[0]
    return 'record LaIndexPair:'+pair+'\n'+'\n'.join(constants)+'\n'+scroll


def harvest():
    src = SRC/'geometry.rs'
    test = OUT/'fixture.rs'
    test.write_text(src.read_text().split('#[cfg(test)]\n', 1)[1])
    exe = OUT/'geometry'
    run('rustc', '--edition=2021', '--test', '-O', 'oracle/geometry.rs', '-o', exe,
        env={'LC_GEOMETRY': str(src), 'LC_FIXTURES': str(test)})
    vectors = OUT/'geometry.tsv'
    vectors.unlink(missing_ok=True)
    log = run(exe, '--test-threads=1', env={'LC_VECTORS': str(vectors)})
    assert b'0 failed' in log
    return vectors.read_bytes()


from vectors import raw, words, generate, stored


def replay(data):
    cases = []
    for line in dict.fromkeys(data.decode().splitlines()):
        a,b,m,unpublished,work,difference=line.split('\t')
        a,b,m=map(json.loads,(a,b,m))
        d=[0]*5
        if difference:
            node,edge,x,y=difference.split()
            edges='box pieces fragments lines scrollport x y width height piece-x piece-y piece-width piece-height line-x line-y line-width line-height port-x port-y port-width port-height scroll-width scroll-height'.split()
            d=[int(node),1+edges.index(edge),int(x!='-')+2*int(y!='-'),int(x) if x!='-' else 0,int(y) if y!='-' else 0]
        d.extend([int(unpublished),int(work),0])
        cases.append(f'pub fn test_lc_geo_{len(cases)}() -> bool:\n\tfacets fuel\n'
                     f'\treturn lc_check_frames(a: {words(a)}, b: {words(b)}, missing: {words(m)}, answer: {words(d)}, text: {raw(difference.encode())})\n')
    tests=join(['oracle/replay.lsrk'])+'\n'+'\n'.join(cases)
    return tests,tests.count('pub fn test_')


def test(source, count, bad=False):
    p=OUT/'replay.lsrk'
    p.write_text(source)
    result=json.loads(run(LASER, 'test', p, '--native-timeout-ms', '3600000', '--json', failure=bad))
    # A rejected file or invalidated executable cannot serve as a caught
    # mutation. Check the selected entry separately from the summary.
    assert result['test_report_version']==2 and result['entry_errors']==0
    assert result['ok'] is (not bad)
    entry,=result['entries']
    assert Path(entry['path']).resolve()==p.resolve() and entry['status']=='complete'
    assert entry['error'] is None
    statuses=[case['status'] for case in entry['tests']]
    assert len(statuses)==count and count>0
    assert statuses.count('passed')==result['passed']
    assert statuses.count('failed')==result['failed']
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['passed']+result['failed']==count and bool(result['failed'])==bad
    return {k:result[k] for k in ['arms','passed','failed']}


def build(path, *flags):
    data=json.loads(run(LASER,'build',path,'--release','--lean',*flags,'--json'))
    assert data.get('ok') or data.get('verification_mode')=='lean4'
    ir=data.get('lean_ir',{})
    n=data.get('lean_approved',ir.get('approved'))
    total=data.get('lean_total',ir.get('total'))
    return dict(approved=n,total=total,residual=total-n)


def native(path,*options):
    # Cargo tracks the included Rust binding, not the archive behind it.
    # Stage fresh outputs. Change the include on every archive change, even
    # if the ABI stayed identical. Skip a relink for provenance-only changes.
    stage=OUT/'native'
    stage.mkdir(exist_ok=True)
    archive='lib'+path.stem+'.a'
    binding=path.stem+'.rs'
    counts=build(path,*options,'--static-lib',stage/archive,'--emit-abi',stage)
    def body(path):
        return b'\n'.join(line for line in path.read_bytes().splitlines()
                           if not line.startswith(b'//'))
    if (not (OUT/archive).is_file() or not (OUT/binding).is_file() or
            (OUT/archive).read_bytes()!=(stage/archive).read_bytes() or
            body(OUT/binding)!=body(stage/binding)):
        for file in [archive, binding]:
            shutil.copyfile(stage/file, OUT/file)
    return counts


def build_owner(source):
    path=OUT/'measurements.lsrk'
    path.write_text(source)
    return native(path,'--owner','LcMeasurements')


def owner_test(bad=False,root=OUT):
    exe=root/'owner-test'
    run('rustc','-O','--edition=2021','--test','oracle/owner.rs',f'-Lnative={root}',
        '-lstatic=measurements','-o',exe,env={'LC_LIB':str(root)})
    log=run(exe,failure=bad)
    assert (b'0 passed; 1 failed' if bad else b'1 passed; 0 failed') in log


def native_imports():
    root=OUT/'imports'
    root.mkdir(exist_ok=True)
    for path in SOURCES:
        shutil.copyfile(path, root/Path(path).name)
    return {module:build(root/(module+'.lsrk'),'--static-lib',root/('lib'+module+'.a'))
            for module in ['geometry','ranges']}


def wasm(path, stack_bytes=None):
    cc=os.environ.get('LASER_WASM_CC','clang')
    os.environ['LA_WASM_CLANG']=cc
    os.environ['LASER_WASM_CC']=str(Path('oracle/wasm-cc.sh').resolve())
    args=[] if stack_bytes is None else [f'--wasm-ld-arg=-zstack-size={stack_bytes}']
    return build(path,'--target=wasm32',*args,'-o',path.with_suffix('.wasm'))


INTEGRATED_GROUPS=['styles','generator','engine','captures','computed','ledger','controls','blocks','columns','grid','flex','position','replaced','equivalence']


def integrated_code(groups):
    # A group can be verified alone with all its dependencies. In the
    # single translation unit, include each identical source exactly once.
    paths=list(map(Path,SOURCES))
    for name in groups:
        manifest=Path(name,'join.txt')
        for line in manifest.read_text().splitlines():
            rel=line.split('#',1)[0].strip()
            if rel: paths.append(manifest.parent/rel)
    distinct={}
    for path in paths:
        distinct.setdefault(hashlib.sha256(path.read_bytes()).digest(),path)
    return layout()+join(distinct.values())


def builds():
    lib=integrated_code(INTEGRATED_GROUPS)
    path=OUT/'corpus.lsrk'
    path.write_text(lib)
    owner=layout()+join(['frames/measurements.lsrk'])
    results={'native':native(path),
             'owner':build_owner(owner),'wasm32':wasm(path),'imports':native_imports()}
    print(results,flush=True)
    return lib,owner,results


def replay_all(lib,owner):
    data=lzma.decompress(Path('oracle/geometry.tsv.xz').read_bytes())
    suites={'geometry':replay(data)[0],**{group:generate(group) for group in ['ranges','pages','scroll']}}
    counts={group:s.count('pub fn test_') for group,s in suites.items()}
    source=lib+'\n'+'\n'.join(suites.values())
    count=sum(counts.values())
    print(counts,flush=True)
    stats=test(source,count)
    measurements=owner.split('owner LcMeasurements:')[0]+Path('oracle/measurements.lsrk').read_text()
    state=test(measurements,measurements.count('pub fn test_'))
    path=OUT/'wtests.lsrk'
    path.write_text(source.replace('pub fn test_lc_', '@export_abi\npub fn test_lc_'))
    build(path,'--target=wasm32','-o',OUT/'wtests.wasm')
    n=int(run('node','oracle/wasm.js',OUT/'wtests.wasm'))
    assert n==count
    owner_test()
    print(f"native {count} + {state['passed']} private, wasm32 {n}, 1 owner lifecycle",flush=True)
    return dict(by_group=counts,tests=stats,measurements=state,wasm32=n,owner_abi=1),suites,data


def audit_scope():
    scope=list(csv.DictReader(Path('scope.tsv').read_text().splitlines(),delimiter='\t'))
    groups=list(csv.DictReader(Path('GROUPS.tsv').read_text().splitlines(),delimiter='\t'))
    rows=list(csv.DictReader(Path('coverage.csv').read_text().splitlines()))
    expected={r['rust_path']:r['group'] for r in scope}
    paths={}
    seen=set()
    for g in groups:
        name=g['group']
        assert name not in seen and re.fullmatch('[a-z][a-z0-9_]*',name)
        assert g['needs']=='-' or set(g['needs'].split(','))<=seen
        seen.add(name)
        for p in g['paths'].split(','):
            assert p not in paths
            paths[p]=name
    assert paths==expected and len(scope)==len(paths)==102
    assert set(paths)=={str(p.relative_to(RUST)) for prefix in ('src','tests')
                        for p in (RUST/'layout/corpus'/prefix).rglob('*.rs')}
    for r in scope:
        assert int(r['rust_lines'])==len((RUST/r['rust_path']).read_bytes().splitlines()),r
    assert sorted(r['rust_path'] for r in rows)==sorted(k for k,v in paths.items() if v=='frames')
    return dict(groups=len(groups),files=len(scope),lines=sum(int(r['rust_lines']) for r in scope),
                lead_files=len(rows),lead_lines=sum(int(r['rust_lines']) for r in rows))


def main():
    lib,owner,results=builds()
    if 'build' in sys.argv: return
    if 'bench' in sys.argv:
        from bench import measure
        return measure(run,SRC,OUT)
    stats,suites,data=replay_all(lib,owner)
    if 'replay' in sys.argv: return
    from workspace import cases, integrate
    from faults import challenge
    assert harvest()==data
    recorded=cases(run)
    for key,value in recorded.items(): assert value==stored(key), key
    stats['vectors']={name:dict(records=len(value.splitlines()),distinct=len(set(value.splitlines())),
                        sha256=hashlib.sha256(value).hexdigest())
                     for name,value in {'geometry':data,**recorded}.items()}
    from harness import grammar
    stats["generated_refused_accepted"]=grammar("corpus")
    stock_index=len(COMMANDS)
    integrated=integrate(run)
    after=len(COMMANDS)
    from seeded import previous, frame_program
    cached=previous('frames',frame_program(suites,owner))
    if cached:
        stats['mutations']=cached['mutations']
    else:
        stats['mutations']=challenge(suites)
        # Compile a separate owner so a mutation never replaces the linked library.
        mutant=OUT/'mutated'
        mutant.mkdir(exist_ok=True)
        (mutant/'measurements.lsrk').write_text(owner.replace('if status==1:', 'if status!=1:'))
        build(mutant/'measurements.lsrk','--owner','LcMeasurements','--static-lib',mutant/'libmeasurements.a',
              '--emit-abi',mutant)
        owner_test(bad=True,root=mutant)
        stats['mutations']['measurements/counters']=dict(was='status==1',became='status!=1',failed=1,total=1)
    commands={'rung1':COMMANDS[:5],'rung2':COMMANDS[5:stock_index]+COMMANDS[after:],
              'rung3':COMMANDS[stock_index:after]}
    result={'exact3_pin':os.environ['EXACT3_PIN'],'compiler_pin':os.environ['K_PIN'],
            'compiler_sha256':hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
            'host':platform.platform(),'rustc':run('rustc','--version').decode().strip(),
            'commands':commands,'scope':audit_scope(),'rung1':results,'rung2':stats,'rung3':integrated}
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    print('evidence written. Mutations refused:',len(stats['mutations']),flush=True)
    if not integrated['matched']:
        raise SystemExit('Stock and K disagree, see evidence.json')
    if not integrated['passed']:
        print('Rung 3 failed. See the stock and K suite results in evidence.json.',file=sys.stderr)
        raise SystemExit(3)


if __name__=='__main__':
    main()
