from pathlib import Path
import sys,os,json,shutil
sys.path.insert(0,str(Path('oracle').resolve()))
from join import stitch,groups
import run
from parser_cases import line_tests,parse_tests,ops_tests,edited_tests
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
if mode not in ('capture','sample','mutations','replay','bench','k','all'):
    sys.exit('unknown mode')
project=Path('parse').resolve()
oracle=project/'oracle'
work=run.work
rows=[row for row in groups() if row['group'] in ('manual','parse')]
stitch(work,rows)
body=(work/'joined.lsrk').read_text()
if mode not in ('k','replay','sample','mutations'):
    run.report['rustc']=run.run('rustc','--version').strip()
    os.environ['XCLI_BUILD']=str(work)
    original=(run.tree/'cli/src/ops/mod.rs').read_text()
    (work/'ops_body.rs').write_text(original[original.index('pub(crate) fn session_unavailable'):])
    adapter=(oracle/'adapter/ops.rs').read_text()
    assert adapter.count('#[cfg(not(unix))]')==1
    (work/'ops_adapter.rs').write_text(adapter.removeprefix('#[cfg(not(unix))]'))
    run.link('../parse/oracle/ops.rs','ops')
    run.run(work/'ops')
    if mode=='capture':
        shutil.copy(work/'ops.json',oracle)
    assert (work/'ops.json').read_bytes()==(oracle/'ops.json').read_bytes()
    run.link('../parse/oracle/line.rs','line')
    run.run(work/'line')
    if mode=='capture':
        shutil.copy(work/'line.json',oracle)
        shutil.copy(work/'edited.json',oracle)
    assert (work/'edited.json').read_bytes()==(oracle/'edited.json').read_bytes()
    assert (work/'line.json').read_bytes()==(oracle/'line.json').read_bytes()
    run.link('../parse/oracle/harvest.rs','harvest')
    run.run(work/'harvest')
    for name in ['unit.bin','custom.bin','hosts.bin','edge.bin','unknown.json','cases.jsonl']:
        if mode=='capture':
            shutil.copy(work/name,oracle)
        assert (work/name).read_bytes()==(oracle/name).read_bytes(),name
    assert (work/'real.bin').read_bytes()==(run.oracle/'grammar.bin').read_bytes()
if mode=='capture':
    shutil.rmtree(work)
    sys.exit(0)
tests=line_tests(oracle)+parse_tests(oracle)+ops_tests(oracle)+edited_tests(oracle)
print(work,flush=True)
if mode=='mutations':
    from controls import mutations
    mutations(run,body,tests)
    shutil.rmtree(work)
    sys.exit(0)
if mode!='sample':
    run.report['tests']=run.replay(body,tests)
    print(run.report['tests'],flush=True)
if mode not in ('replay','sample'):
    run.build(body)
    print(run.report['lean'])
if mode=='bench':
    from compare import measure
    measure(run,oracle)
if mode in ('all','sample','k'):
    # Check the private sentinel before the range formatter can clamp it.
    hook='''
@export_abi
pub fn xcli_start_probe(line: Slice[u8], i: u32) -> u32:
	return xcli_p_start(line:, i:)
'''
    (work/'manual.lsrk').write_text(body+hook)
    exports=['live_span','live_line','start_probe','line','target_at','edit_line','span','nearest','parse','unknown_verb','session_unavailable','refusal','help_fix']
    flags=[x for name in exports for x in ['--wasm-export','laser_xcli_'+name]]
    wasm=json.loads(run.run(run.laser,'build','manual.lsrk','--release','--lean','--target=wasm32',*flags,'--json'))
    assert wasm['ok'] and wasm['verification_mode']=='lean4'
    run.report['wasm32']=dict(approved=wasm['lean_approved'],residual=wasm['lean_total']-wasm['lean_approved'],
                              calls=int(run.run('node',oracle/'wasm.mjs')))
    print(run.report['wasm32'],flush=True)
if mode=='all':
    os.environ['XCLI_BUILD']=str(work)
    from controls import skip
    skip(oracle,work)
    run.link('../parse/oracle/bypass.rs','skip','-L','.','-lstatic=manual')
    run.report['adapter_skips_refused']=int(run.run(work/'skip'))
    assert run.report['adapter_skips_refused']==10
    run.link('../parse/oracle/probe.rs','pg','-L','.','-lstatic=manual')
    run.report['generated']=json.loads(run.run(work/'pg','1000000'))
    print(run.report['generated'],flush=True)
    from controls import mutations
    run.report['mutations']=mutations(run,body,tests)
    (project/'evidence.json').write_text(json.dumps(run.report,indent=2)+'\n')
shutil.rmtree(work)
