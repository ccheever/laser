import sys,os,subprocess,tempfile,json
from pathlib import Path as P
import check,providers

name=sys.argv[1]
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    src=P(d)/'mutant.lsrk'
    if name=='covered':
        replay=P('oracle/replay.lsrk').read_text()
        code=P('covered.lsrk').read_text()+replay[:replay.index('fn ce_routes_check_entry')]
        rows=[]
        for line in P('oracle/coverage.jsonl').read_text().splitlines():
            t,a,b,entries,result=json.loads(line)
            rows.append(f'ce_routes_check_coverage(tabs: {str(bool(t)).lower()}, start: {a}, end: {b}, data: {check.words(entries)}, expected: {check.words(result)})')
        rows.extend(x for x in check.trace_cases.expressions(check.words) if 'ce_routes_check_coverage' in x)
        for i in range(0,len(rows),8):
            code+='\npub fn test_ce_coverage_'+str(i)+'() -> bool:\n'+''.join('\tif not '+r+': return false\n' for r in rows[i:i+8])+'\treturn true\n'
    elif name=='spelling':
        code=P('vendor/route/values.lsrk').read_text()+providers.take('vendor/route/location.lsrk','rtLocation')+P('vendor/route/vendor/location/store.lsrk').read_text()+providers.take('vendor/route/vendor/location/url.lsrk','loc_concat')+providers.spelling()+P('oracle/spelling_cases.lsrk').read_text().expandtabs(2)
    elif name=='packet':
        code=providers.route()+P('oracle/packet_cases.lsrk').read_text().expandtabs(2)
        src=P(d)/'route.lsrk'
        src.write_text(code)
        subprocess.run([os.environ['LASER'],'test',src],check=True)
        if '--fast' in sys.argv: sys.exit(0)
        src.write_text(code.replace('pub fn test_ce_routes_', '@export_abi\npub fn test_ce_routes_'))
        probe=P('oracle/packet_probe.rs').read_text().replace('fn main() {', 'fn main() { assert!(test_ce_routes_direct().unwrap()); assert!(test_ce_routes_verbs().unwrap()); assert!(test_ce_routes_parent().unwrap());')
        (P(d)/'probe.rs').write_text(probe)
        subprocess.run([os.environ['LASER'],'build',src,'--lean','--target=native64','--release','--emit-abi','abi','--static-lib','abi/libprovider.a'],cwd=d,check=True)
        subprocess.run(['rustc','--edition=2021','probe.rs','-L','abi','-lstatic=provider'],cwd=d,check=True)
        subprocess.run(['./probe'],cwd=d,check=True)
        sys.exit(0)
    elif name in ('visits','reader'):
        src=P(d)/'routes.lsrk'
        files=['routing.lsrk','visits.lsrk'] if name=='visits' else ['cache.lsrk','reader_row.lsrk','reader.lsrk']
        src.write_text(providers.deps().replace('  ','\t')+providers.shared('visit_store' if name=='visits' else 'shown')+providers.join(files+['oracle/'+name+'_test.lsrk']))
        subprocess.run([os.environ['LASER'],'test',src],check=True)
        if '--fast' in sys.argv: sys.exit(0)
        (P(d)/'book.rs').write_text(P('oracle/book.rs' if name=='visits' else 'oracle/reader.rs').read_text())
        subprocess.run([os.environ['LASER'],'build',src,'--lean','--target=native64','--release','--emit-abi','abi','--static-lib','abi/libroutes.a'],cwd=d,check=True)
        subprocess.run(['rustc','--edition=2021','book.rs','--cfg','sweep','-L','abi','-lstatic=routes'],cwd=d,check=True)
        subprocess.run(['./book'],cwd=d,check=True)
        sys.exit(0)
    elif name=='selection':
        code=providers.deps().replace('  ','\t')+providers.join(['routing.lsrk','selection.lsrk','oracle/selection_test.lsrk'])
    elif name=='flight':
        code=providers.shared('commands')+providers.join(['dialogs.lsrk','flight_row.lsrk','flight.lsrk','oracle/flight_test.lsrk'])
    elif name=='actions':
        code=providers.take('vendor/windows/window.lsrk','ce_broadcast_auth_fence_if_attached').replace('  ','\t')+providers.shared('visit_store')+providers.join(['navigation.lsrk','actions.lsrk','oracle/actions_test.lsrk'])
    elif name in ('mounts','cursor'):
        code=providers.take('vendor/base/007/number.lsrk','base_integer').replace('  ','\t')+providers.shared('shown')+providers.join(['cache.lsrk',name+'.lsrk','oracle/'+name+'_test.lsrk'])
    elif name=='cache':
        code=providers.take('vendor/base/007/number.lsrk','base_integer').replace('  ','\t')+providers.shared('shown')+providers.join(['cache.lsrk','oracle/tests.lsrk'])
    elif name=='routing':
        replay=P('oracle/replay.lsrk').read_text()
        body=replay[replay.index('fn ce_routes_check_entry'):replay.index('fn ce_routes_check_batch')]
        code=providers.deps().replace('  ','\t')+P('routing.lsrk').read_text()+P('oracle/routing_test.lsrk').read_text()+body
        rows=[x for x in check.trace_cases.expressions(check.words) if 'ce_routes_check_entry' in x]
        for i in range(0,len(rows),8):
            code+='\npub fn test_ce_entries_'+str(i)+'() -> bool:\n'+''.join('\tif not '+r+': return false\n' for r in rows[i:i+8])+'\treturn true\n'
    else:
        code=''
        if name=='navigation': code=providers.take('vendor/windows/window.lsrk','ce_broadcast_auth_fence_if_attached').replace('  ','\t')
        if name=='guards': code+=P('dialogs.lsrk').read_text()
        code+=P(name+'.lsrk').read_text()+P('oracle/'+name+'_test.lsrk').read_text()
    src.write_text(code)
    subprocess.run([os.environ['LASER'],'test',src],check=True)
