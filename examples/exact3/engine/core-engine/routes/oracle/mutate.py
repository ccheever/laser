import sys,os,subprocess,tempfile
from pathlib import Path as P
import check,providers

name=sys.argv[1]
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    src=P(d)/'mutant.lsrk'
    if name=='cache':
        code=providers.take('vendor/base/006/number.lsrk','base_integer').replace('  ','\t')+P('cache.lsrk').read_text()+P('oracle/tests.lsrk').read_text()
    elif name=='routing':
        code=check.source()+check.replay()
    else:
        code=''
        if name=='navigation': code=providers.take('vendor/windows/window.lsrk','ce_broadcast_auth_fence_if_attached').replace('  ','\t')
        if name=='guards': code+=P('dialogs.lsrk').read_text()
        code+=P(name+'.lsrk').read_text()+P('oracle/'+name+'_test.lsrk').read_text()
    src.write_text(code)
    subprocess.run([os.environ['LASER'],'test',src],check=True)
