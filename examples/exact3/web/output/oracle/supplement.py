"""Collect the observed controls. Never promote a missing or failed run."""
from pathlib import Path as P
import re,subprocess,os,json,collections

def native(work,report):
    import shutil
    shutil.copy('oracle/fuzz.rs',work)
    shutil.copy('oracle/map_cases.rs',work)
    shared=P('../shared/adapter/file_map.rs').resolve(strict=True)
    (work/'host_map.rs').write_text('#[path="'+str(shared)+'"] mod file_map;\n')
    rust=(P(os.environ['RUST_TREE'])/'web/src/output.rs').read_text()
    start=rust.index('    let mut assets: BTreeMap')
    stop=rust.index('    let mut keys = BTreeMap::new();',start)
    (work/'original_union.rs').write_text('{'+rust[start:stop]+'(assets,names)}')
    source=P(os.environ['RUST_TREE'])/'web/src/agent_manifest.rs'
    manifest=source.read_text()
    decl=next(line for line in manifest.splitlines() if line.startswith('pub const SIDECAR_PATH'))
    sig='fn attach_names(files:&mut BTreeMap<String,Vec<u8>>,assets:&BTreeMap<String,()>,bytes:Vec<u8>)->Result<(),Box<Diagnostic>> {'
    (work/'original_sidecar.rs').write_text(decl+'\n'+sig+'\n'+manifest[manifest.index('    let target_folded'):])
    first=rust.index('pub(crate) fn folded')
    (work/'original_ascii.rs').write_text(rust[first:rust.index('    let nfd =',first)]+'    unreachable!()\n}\n')
    args=['rustc','-Awarnings','--edition=2021','-O',work/'fuzz.rs','-L',work,'-lstatic=output','-o',work/'fuzz']
    subprocess.run(args,check=True)
    counts=subprocess.check_output([work/'fuzz'],text=True)
    result=dict(zip(['local','html','module_bytes','inventory','measurement','delivery_maps','publication_maps','sidecar_maps'],map(int,counts.split())))
    assert result['local']>=1000000 and result['html']>=1000000 and result['inventory']>=100000 and result['measurement']>=1000000 and result['delivery_maps']>=1000000 and result['publication_maps']>=1000000 and result['sidecar_maps']>=1000000
    report['native_fuzz']=result
    report['commands']+=[' '.join(map(str,args)).replace(str(work),'$TMPDIR'),'$TMPDIR/fuzz']
    report['local_differential']=local_audit(work,report)

def local_audit(work,report):
    """Unmodified Rust local_delivery::check against the production adapter,
    whole and in parts, panics included (F1), and three scripts around 4 GiB (F4)."""
    import shutil
    audit=work/'audit'
    audit.mkdir(exist_ok=True)
    for name in ['audit.rs','wide.rs','local-cases']: shutil.copy('oracle/'+name,audit)
    shutil.copy('oracle/adapter/local.rs',audit/'adapter_local.rs')
    shutil.copy(work/'output.rs',audit)
    rust=P(os.environ['RUST_TREE'])/'web/src'
    for name in ['local_delivery.rs','mutation.js']: shutil.copy(rust/name,audit)
    args=['rustc','-Awarnings','--edition=2021','-O',audit/'audit.rs','-L',work,'-lstatic=output','-o',audit/'audit']
    subprocess.run(args,check=True)
    edge,count,panics=map(int,subprocess.check_output([audit/'audit','1000000'],text=True).split())
    assert count>=1000000 and edge>=16*len(P('oracle/local-cases').read_text().splitlines()) and panics>0
    wide=subprocess.check_output([audit/'audit','wide'],text=True).strip()
    assert wide=='[4294967295, 4294967296, 4294967308]',wide
    report['commands']+=[' '.join(map(str,args)).replace(str(work),'$TMPDIR'),'$TMPDIR/audit/audit 1000000','$TMPDIR/audit/audit wide']
    return dict(edge_comparisons=edge,generated=count,rust_panics_matched=panics,wide_lengths=wide)

def verify_trace(report):
    web=report['integrated']['exact-static-web']
    required=['web_build_with_agent_manifest','web_output_agent_attach','web_output_agent_map','web_output_agent_packet','web_output_write','web_output_inventory','web_output_publication','web_output_result','web_output_summary','web_output_digest',
              'web_measure_brotli_parallel','web_output_step','web_output_collect','web_local_delivery_check','web_output_revision',
              'web_check_document_assets','web_open_document','web_output_folded','web_delivery_prepare','web_output_delivery_map','web_output_delivery_order','web_output_delivery_entry']
    required+=['web_append_scheme','web_brotli_bytes','web_covering_css','web_covering_script_if',
               'web_delivery_prepare_for_build','web_document_sheet','web_is_tabpanel','web_output_config',
               'web_output_conflict','web_plan_has_tabpanel']
    # A substituted Rust answer can have the correct value but no ABI receipt.
    # Check the receipt predicate independently of libtest exit status.
    def missing(calls):
        return [entry for entry in required if calls.get(entry,0)<=0]
    web['missing_calls']=missing(web['calls'])
    report['trace_removals']=[]
    if not web['missing_calls']:
        for name in required:
            replay=web['calls'].copy()
            del replay[name]
            assert missing(replay)==[name]
            report['trace_removals'].append(name)
    # Exit codes are judged by oracle/gate.py against stock Rust by test name.
    return not web['missing_calls'] and all(
        row.get('passed',0)>0 and row['calls']
        for row in report['integrated'].values())

def prior(report):
    report['earlier_attempts']=[
        dict(stage='Contract overlay',exit=101,output='oracle/initial-build.txt',resolution='documented web_bytes and rebuilt'),
        dict(package='exact-session-web',exit=101,output='oracle/exact-session-web.txt',
             summary='sandbox denied ps and loopback. Interrupted nested exact-cli builds without offline and locked flags.')]

if __name__=='__main__':
    work=P(os.environ['CARGO_TARGET_DIR'])/'web-output'
    report=json.loads(P('evidence.json').read_text())
    native(work,report)
    print(report['native_fuzz'])
    (work/'fuzz.json').write_text(json.dumps(report['native_fuzz']))
