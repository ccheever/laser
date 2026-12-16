"""Build the progress writer with only the declarations it calls."""
import sys,shutil,tempfile,os,subprocess
from pathlib import Path
sys.path.insert(0,'oracle')
import vectors_step
def definition(name,where):
    text=Path(where).read_text()
    i=text.index('fn '+name+'(')
    return text[i:text.index('\n\n',i)]
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    w=Path(work)
    for p in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(p,w)
    shutil.copy('shared/step_output.lsrk',w)
    source=Path('release/step.lsrk').read_text()
    source+='\n'+definition('xcli_copy','manual/words.lsrk')+'\n'
    source+=definition('ast_event','release/vendor/stamp/lib.lsrk')+'\n'
    source+=vectors_step.replay(Path('release/oracle'))
    (w/'sample.lsrk').write_text(source)
    sys.exit(subprocess.call([os.environ['LASER'],'test','sample.lsrk','--json'],cwd=w))
