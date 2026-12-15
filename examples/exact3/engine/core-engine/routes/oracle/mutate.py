import sys,os,subprocess,tempfile
from pathlib import Path as P
import check,providers

name=sys.argv[1]
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    src=P(d)/'mutant.lsrk'
    if name=='cache':
        code=providers.take('vendor/base/007/number.lsrk','base_integer').replace('  ','\t')+P('cache.lsrk').read_text()+P('oracle/tests.lsrk').read_text()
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
