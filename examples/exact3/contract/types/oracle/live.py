"""Exercise the two K consumers with real normalized and expanded documents."""
import json
from pathlib import Path
import shutil
import struct

PROVIDER=Path('vendor/contract/syntax/2eb275736a')
MODULES=('checked','checked_shapes','component_lookup','publish','lexical','advice','inferred','operands')

def build(ctx):
    """Verify the standalone K import graph without the CLI fixtures or Rust."""
    directory=ctx.work/'live-api'
    directory.mkdir()
    for path in [PROVIDER/'document.lsrk',PROVIDER/'expanded.lsrk',
                 *(Path('shared',m+'.lsrk') for m in MODULES),
                 *sorted(Path('shared/live').glob('*.lsrk'))]:
        shutil.copy(path,directory)
    for opts in ([],['--target=wasm32']):
        print('Live API',opts,ctx.verify('live-api/computed.lsrk',*opts),flush=True)

def stage(ctx):
    modules=[*sorted(Path('oracle/consumers/cli').glob('*.lsrk')),
             *sorted(PROVIDER.glob('*.lsrk')),*(Path('shared',m+'.lsrk') for m in MODULES),
             *sorted(Path('shared/live').glob('*.lsrk'))]
    for path in modules:
        shutil.copy(path,ctx.work)
    paths=modules+[Path('oracle',name) for name in ('live.rs','live.py','live.js','test_live.lsrk','test_expansion.lsrk','live-vectors.txt')]
    ctx.report['inputs']={str(p):ctx.sha(p) for p in paths}
    fixture=Path('oracle/test_expansion.lsrk').read_text()
    reader=fixture[fixture.index('  var raw:'):fixture.index('  var found:')]
    assert reader.count('return false')==2
    reader=reader.replace('return false','return 1',1).replace('return false','return 2')
    body=Path('oracle/test_live.lsrk').read_text().replace('  // SOURCE READER\n',reader)
    native=wasm=body
    vectors=Path('oracle/live-vectors.txt').read_text().splitlines()
    assert len(vectors)==6
    for i,line in enumerate(vectors):
        src,*words=line.split()
        case,tag,purity,external,faults=map(int,words[:5])
        assert i==case and len(words)==5+6*faults
        sites=b''.join(struct.pack('<4I',*map(int,words[k+2:k+6])) for k in range(5,len(words),6))
        args=(f'src: {ctx.lit(bytes.fromhex(src))}, sample: {case}, tag: {tag}, purity: {purity}, '
              f'external: {external}, faults: {faults}, expected: {ctx.lit(sites)}')
        native+=f"""
pub fn test_ct_live_{i}() -> bool:
  var scratch: FixedArray[u64,4096]=fixed_new()
  return ct_run_live({args}, edit scratch: scratch.as_mut_slice())==0
"""
        wasm+=f"""
@export_abi
pub fn ct_live_{i}(edit scratch: Slice[u64]) -> u32:
  return ct_run_live({args}, edit scratch:)
"""
    (ctx.work/'native.lsrk').write_text(native)
    (ctx.work/'wasm.lsrk').write_text(wasm)
    return len(vectors)

def check(ctx):
    ctx.report['entry']='./check.sh live'
    ctx.build_reference()
    ctx.compile_rust('live','--extern',ctx.external('contract_syntax'))
    assert ctx.run('./live')==Path('oracle/live-vectors.txt').read_text()
    total=stage(ctx)
    ctx.report['wasm32']=ctx.verify('wasm.lsrk','--target=wasm32')
    ctx.run(ctx.laser,'build','wasm.lsrk','--lean','--release','--target=wasm32','-o','live.wasm')
    assert int(ctx.run('node',ctx.root/'oracle/live.js','live.wasm'))==total
    print('Live Wasm',total,flush=True)
    ctx.report['native']=ctx.verify('native.lsrk')
    result=json.loads(ctx.run(ctx.laser,'test','native.lsrk','--json'))
    assert result['ok'] and result['passed']==total and set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert ctx.sha(Path(ctx.laser))==ctx.report['compiler_sha256']
    ctx.report.update(arms=result['arms'],passed=result['passed'])
    (ctx.work/'live-evidence.json').write_text(json.dumps(ctx.report,indent=2)+'\n')
    print('Live native',total,flush=True)
