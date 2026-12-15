from pathlib import Path
import re,shutil,hashlib,os

def vendored():
    # A sibling checkout may advance independently of this immutable snapshot.
    locked={name:digest for digest,name in (line.split('  ',1)
        for line in Path('vendor.sha256').read_text().splitlines())}
    assert set(locked)=={str(f) for f in Path('vendor').rglob('*.lsrk')},'vendor inventory mismatch'
    recorded={}
    snapshots=sorted(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    latest=snapshots[-1].name
    for f in sorted(Path('vendor').rglob('*.lsrk')):
        relative=f.relative_to('vendor')
        if relative.parts[0]=='base':
            name=relative.relative_to('base')
            matches=[p.name for p in snapshots if (p/name).is_file() and (p/name).read_bytes()==f.read_bytes()]
            print(f,'matches base snapshots',matches,flush=True)
            assert latest in matches, (f,'refresh from snapshot',latest)
        recorded[str(f)]=hashlib.sha256(f.read_bytes()).hexdigest()
        assert recorded[str(f)]==locked[str(f)],f
    return dict(files=len(recorded),base=latest,sha256=hashlib.sha256(str(recorded).encode()).hexdigest())

def wasm(work,run,laser):
    tests=re.findall(r'^pub fn (test_aw_\w+)\(', (work/'suite.lsrk').read_text(),re.M)
    args=[s for t in tests for s in ('--wasm-export','laser_'+t)]
    run(laser,'build','suite.lsrk','--lean','--target=wasm32','--release',*args,'-o','world.wasm')
    shutil.copyfile('oracle/run.mjs',work/'run.mjs')
    print(run('node','run.mjs',str(len(tests))),flush=True)
    return dict(passed=len(tests),bytes=(work/'world.wasm').stat().st_size)

def math_check(work,run,laser):
    import json
    meta=run('cargo','build','--offline','--locked','-p','libm@0.2.16','--message-format=json',
        cwd=Path(os.environ['RUST_TREE']).resolve()/'game')
    artifact,=[Path(name) for line in meta.splitlines() for item in [json.loads(line)]
        if item.get('reason')=='compiler-artifact' and item['target']['name']=='libm'
        for name in item['filenames'] if name.endswith('.rlib')]
    shutil.copyfile(artifact,work/'liblibm.rlib')
    shutil.copyfile('oracle/math.rs',work/'math.rs')
    run('rustc','--edition=2021','-O','math.rs','--extern','libm=liblibm.rlib','-L','.','-l','static=world','-o','math')
    data=run('./math')
    cases=re.findall(r'^(\d+) (\d+)$',data,re.M)
    assert len(cases)==128
    k='\npub fn test_aw_round_bits() -> bool:\n'
    for x,y in cases:
        if int(y)&0x7fffffffffffffff>0x7ff0000000000000:
            k+=f'\tif (base_round({x})&0x7fffffffffffffff)<=0x7ff0000000000000: return false\n'
        else: k+=f'\tif base_round({x})!={y}: return false\n'
    (work/'round.lsrk').write_text((work/'world.lsrk').read_text()+k+'\treturn true\n')
    assert '1/1 passed' in run(laser,'test','round.lsrk')
    m=re.search(r'round (\d+) (\d+) (\d+)',data)
    return dict(function='round',libm='0.2.16',paired_inputs=int(m[1]),platform_differences=int(m[2]),max_ulp=int(m[3]),bit_vectors=len(cases))
