"""Exercise the affected implementation with committed vectors inside kmutate's copy."""
import os,sys,tempfile,subprocess
from pathlib import Path
import replay
def program(module):
    files=['types','lib']
    if module=='paged':files.append('session')
    if module=='styled':files.append('opening')
    if module=='catalog': files=['vendor/store/collection-api/vendor/base/text','vendor/store/collection-api/lib','vendor/store/collection-api/digest']+files
    if module!='lib':files.append(module)
    if module in ('lib','clock'):files.append('links')
    src='\n'.join(Path(f+'.lsrk').read_text() for f in files)
    tags={'opening':{'bound','header','identity','column'},'clock':{'clocks'},'session':{'cursor','debt','scroll','boot','publish'},'rows':{'measure','window','row'},'lib':{'sets','turn'},'links':{'links'},'paged':{'next','ack'},'door':{'admit'},'served':{'inexact'},'development':{'typing'},'hook':{'arg','override'},'styled':{'style'},'catalog':{'catalog'}}
    tests=replay.generate(Path('oracle/observed.txt').read_text(),tags.get(module,{'none'}))
    private=Path('oracle/private',module+'.lsrk')
    if private.exists():tests+=private.read_text()
    if module=="catalog":
        from vectors import catalog_edges
        tests+=catalog_edges()
    if module in ('lib','links'):
        from vectors import cases
        tests+=cases(Path('oracle/vectors.txt').read_text())
    return src,tests

if __name__=="__main__":
    src,tests=program(sys.argv[1])
    with tempfile.TemporaryDirectory() as d:
        f=Path(d)/'mutation.lsrk'
        f.write_text(src+tests)
        sys.exit(subprocess.call([os.environ['LASER'],'test',str(f)],env=dict(os.environ,CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if sys.platform=='darwin' else os.environ))
