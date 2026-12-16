import json,os,shutil,sys
from pathlib import Path
sys.path[:0]=[str(Path('oracle').resolve()),str(Path('parse/oracle').resolve())]
from join import stitch,groups
from parser_cases import loan
from replay import lit
from operations import operations
from explain import explanations
from tables import capture,tables
from metadata import capture_metadata,metadata
from schema_cases import inputs,outputs,limits

import run
import refusals
from fixtures import fixtures
import re
version = run.run(run.laser,'--version').strip()
run.report['compiler'] = re.search(r'git=([0-9a-f]{40})', version).group(1)
run.report['compiler_version'] = version
assert run.report['compiler'] == os.environ['LASER_PIN']

mode=sys.argv[1] if len(sys.argv)>1 else 'all'
assert mode in ('all','k','replay','sample','bench','diff','integration','faults')
oracle=Path('catalog/oracle').resolve()
assert (oracle.parent/'vendor/base/dg_reader.lsrk').read_bytes()==b'\n'.join(
    (oracle.parent/'vendor/toml'/(module+'.lsrk')).read_bytes()
    for module in ('reader','position','diagnostic'))
if mode!='sample':
    base=oracle.parents[2]/'base'
    snapshot=max(p for p in (base/'snapshot').iterdir() if p.name.isdecimal())
    matched={}
    for src in [*Path('vendor/base').glob('*.lsrk'),Path('catalog/vendor/base/digest.lsrk'),
                *Path('catalog/vendor/toml').glob('*.lsrk')]:
        name=Path('toml')/src.name if src.parent.name=='toml' else Path(src.name)
        ref=snapshot/name
        if name==Path('toml/diagnostic.lsrk') and not ref.exists():
            ref=base/name
        assert src.read_bytes()==ref.read_bytes(),src
        matched[str(src)]=str(ref.relative_to(base))
    run.report['base']=matched
    print('Base sources',matched,flush=True)
work=run.work
print(work,flush=True)
stitch(work,[r for r in groups() if r['group'] in ('manual','parse','catalog')])
body=(work/'joined.lsrk').read_text()
if mode in ('all','bench','diff'):
    run.report['rustc']=run.run('rustc','--version').strip()
    run.link('../catalog/oracle/schemas.rs','schemas',crates=('toml','serde'))
    run.link('../catalog/oracle/invalid.rs','invalid')
    run.link('../catalog/oracle/fixtures.rs','fixtures-run')
    run.run(work/'fixtures-run')
    assert (oracle/'fixtures.json').read_bytes()==(work/'fixtures.json').read_bytes()
    assert refusals.capture_invalid(work/'invalid') == (oracle/'invalid.json').read_text()
    run.report['schema_failures']=len(json.loads((oracle/'invalid.json').read_text()))
    run.run(work/'schemas')
    rust_builder=Path((work/'rust-builder').read_text())
    capture(run.tree,rust_builder,work)
    capture_metadata(rust_builder,work)
    run.report["metadata_vectors"]=len(json.loads((work/'metadata.json').read_text()))
    for file in ['tables.bin','tables.json','metadata.json']:
        assert (work/file).read_bytes()==(oracle/file).read_bytes(),file
    run.report['builder_vectors']=len(json.loads((work/'tables.json').read_text()))
    for file in ['input.jsonl','output.jsonl','deep.json']:
        assert (work/file).read_bytes()==(oracle/file).read_bytes(),file
    env=(run.tree/'cli/tables/envelope.schema.json').read_bytes()
    assert (oracle.parent/'envelope.lsrk').read_text().strip()=='const XCLI_ENVELOPE: Slice[u8]='+lit(env)
    record=(work/'record.json').read_bytes()
    assert (oracle.parent/'vendor/diag/data.lsrk').read_text().splitlines()[0]=='const DG_SCHEMA: Slice[u8]='+lit(record)
    run.link('../catalog/oracle/harvest.rs','harvest')
    run.run(work/'harvest')
    archive=(work/'archive.bin').read_bytes()
    assert (oracle.parent/'archive.lsrk').read_text().strip()=='const XCLI_FIXTURES: Slice[u8]='+lit(archive)
    diag=(run.tree/'diag/tables/diagnostics.toml').read_bytes()
    assert (oracle.parent/'vendor/diag/data.lsrk').read_text().splitlines()[1]=='const DG_TABLE: Slice[u8]='+lit(diag)
    for file in ['cases.jsonl','meta.json','ops.bin','ops.json','explain.bin','explain.json']:
        assert (work/file).read_bytes()==(oracle/file).read_bytes(),file
version,envelope,verbs,diagnostics=json.loads((oracle/'meta.json').read_text())
cases=list(map(json.loads,(oracle/'cases.jsonl').read_text().splitlines()))
assert len(cases)>=verbs
tests=[]
for index,(verb,args,target,want) in enumerate(cases):
    tests.extend([f'pub fn test_xcli_catalog_{index}() -> bool:', '\tfacets fuel',
        f'\tvar dst: FixedArray[u8, {len(want)}]=fixed_new()'])
    if verb=='version':
        call=f'xcli_version(g: XCLI_GRAMMAR, version: {lit(version)}, envelope: {envelope}, diagnostics: {diagnostics}, '
    else:
        assert verb=='help'
        tests.extend(['\tvar line: FixedArray[u8, 512]=fixed_new()',
            f'\tlet n=xcli_line(args: {lit(loan(args))}, edit dst: line.as_mut_slice())',
            '\tvar row: FixedArray[u32, 128]=fixed_new()',
            '\tvar text: FixedArray[u8, 8192]=fixed_new()'])
        call=(f'xcli_help(g: XCLI_GRAMMAR, line: line.as_slice().take(as_u32(n)), target: {lit(target or "")}, '
              f'present: {str(target is not None).lower()}, edit row: row.as_mut_slice(), edit text: text.as_mut_slice(), ')
    tests.append(f'\tif {call}edit dst: dst.as_mut_slice().take_mut({len(want)-1}))!=-1: return false')
    tests.append(f'\tif {call}edit dst: dst.as_mut_slice())!={len(want)}: return false')
    tests.append(f'\treturn dst.as_slice().eq_at(0,{lit(want)})')
tests='\n'.join(tests)+'\n'
if mode in ('all','k','bench','diff','integration'):
    run.build(body)
    print(run.report['lean'],flush=True)
if mode not in ('sample','integration','bench','faults'):
    run.report['tests']=run.replay(body,tests+fixtures(oracle,run.report)+refusals.replay(oracle)+inputs(oracle)+outputs(oracle)+limits(oracle)+operations(oracle)+explanations(oracle)+tables(oracle)+metadata(oracle))
    print({k:v for k,v in run.report['tests'].items() if k!='entries'},flush=True)
if mode in ('all','k','sample','diff'):
    (work/'manual.lsrk').write_text(body+'''
@export_abi
pub fn xcli_quote_probe(s: Slice[u8], edit dst: Slice[u8]) -> i64:
	facets fuel
	var p: u32=0
	if not xcli_c_quoted(edit d: dst, edit p:, s:): return -1
	return as_i64(p)
@export_abi
pub fn xcli_field_probe(g: Slice[u8], row: u32, host: bool, edit dst: Slice[u8]) -> i64:
	facets fuel
	var p: u32=0
	let op=xcli_op(data: g, row:)
	if host:
		if not xcli_ci_host(g:, op:, edit d: dst, edit p:): return -1
	else:
		if not xcli_ci_object(g:, global: g.read_u32_le(12), local: op.flags, edit d: dst, edit p:): return -1
	return as_i64(p)
@export_abi
pub fn xcli_flags_probe(g: Slice[u8], edit dst: Slice[u8]) -> i64:
	facets fuel
	var p: u32=0
	if not xcli_ct_parameters(g:, list: g.read_u32_le(12), flags: true, edit d: dst, edit p:): return -1
	return as_i64(p)
@export_abi
pub fn xcli_lossy_probe(s: Slice[u8], edit dst: Slice[u8]) -> i64:
	facets fuel
	return xcli_ce_lossy(s:, edit tmp: dst)
@export_abi
pub fn xcli_files_probe(s: Slice[u8], edit tmp: Slice[u8], edit dst: Slice[u8]) -> i64:
	facets fuel
	var p: u32=0
	if not xcli_ce_files(tree: s, edit tmp:, edit d: dst, edit p:): return -1
	return as_i64(p)
@export_abi
pub fn xcli_list_probe(s: Slice[u8], edit e: Slice[u32], edit b: Slice[u8], edit dst: Slice[u8]) -> i64:
	facets fuel
	if base_toml(s:, edit events: e, edit text: b)<0: return -2
	var p: u32=0
	let list=xcli_b_get(e:, b:, parent: 0, key: b"hosts")
	if not xcli_bg_list(e:, b:, list:, which: 0, edit d: dst, edit p:): return -1
	return as_i64(p)
''')
    flags=[s for name in ['catalog','git_text','value_tokens','build_table','schema_error','metadata','list_probe','files_probe','flags_probe','lossy_probe','version','line','help','input','output','quote_probe','row','operations','field_probe','explain'] for s in ['--wasm-export','laser_xcli_'+name]]
    wasm=json.loads(run.run(run.laser,'build','manual.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=2097152','--wasm-export','laser_dg_compile',*flags,'--json'))
    assert wasm['ok'] and wasm['verification_mode']=='lean4'
    run.report['wasm32']=dict(approved=wasm['lean_approved'],residual=wasm['lean_total']-wasm['lean_approved'],
                              calls=int(run.run('node',oracle/'wasm.mjs')))
    print(run.report['wasm32'],flush=True)
if mode in ('all','bench','diff'):
    os.environ['XCLI_BUILD']=str(work)
    shutil.copy(run.oracle/'grammar.bin',work)
    shutil.copy(oracle/'adapter/catalog.rs',work)
    run.link('../catalog/oracle/trial.rs','trial','-L','.','-lstatic=manual')
    run.report['adapter_calls']=int(run.run(work/'trial'))
    assert run.report['adapter_calls']==len(cases)+sum(len(json.loads((oracle/file).read_text())) for file in ('ops.json','explain.json'))
    from integration import builder
    k_builder=builder(run.oracle,work,'manual')
    capture(run.tree,k_builder,work)
    capture_metadata(k_builder,work)
    for file in ['tables.bin','tables.json','metadata.json']:
        assert (work/file).read_bytes()==(oracle/file).read_bytes(),file
    run.report['builder_adapter']=run.report['builder_vectors']
    run.report['row_calls']=verbs
    run.report['schema_calls']=2*verbs
    run.report['deep_schema_calls']=len(json.loads((oracle/'deep.json').read_text()))
    from probe import typed,build_answers,schema_panics
    run.report["schema_panic_replacements_refused"]=schema_panics(oracle,run)
    run.report['builder_bypass_refused']=build_answers(oracle,run)
    run.report['bypass_refused']=typed(oracle,run)
if mode in ('all','diff'):
    from generated import compare
    run.report['generated']=compare(run,oracle)
    print(run.report['generated'],flush=True)
if mode=='bench':
    from timing import measure
    measure(work,oracle,run.report)
if mode in ('all','faults'):
    from batch import verify
    from sweep import digest
    run.report['directed_sha256']=digest()
    run.report['mutations']=verify(run,body,tests,oracle)
    print('Refused',len(run.report['mutations']),flush=True)
    if mode=='faults':
        (oracle/'directed.json').write_text(json.dumps(run.report,indent=2)+'\n')
if mode=='all':
    from sweep import recorded
    run.report['sweep']=recorded()
if mode in ('all','integration'):
    from suites import suites
    run.report['rustc']=run.run('rustc','--version').strip()
    run.report['integration']=suites(run.oracle,work,run.tree)
if mode in ('all','k','diff','integration'):
    name={'k':'k-only.json','integration':'integration.json','diff':'differential.json'}.get(mode,'evidence.json')
    (oracle.parent/name).write_text(json.dumps(run.report,indent=2)+'\n')
    if 'integration' in run.report:
        assert all(s['same_test_outcomes'] for s in run.report['integration']['adapter'].values())
shutil.rmtree(work)
