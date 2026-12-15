from pathlib import Path as P
import os,sys,subprocess
from join import join
import vectors
def tests():
    return P('oracle/private.lsrk').read_text()+P('oracle/components.lsrk').read_text()+P('oracle/payload_tests.lsrk').read_text()+vectors.dialogs(retain=True)+vectors.tabs()+vectors.nav()+vectors.side()
if __name__=='__main__':
    path=P(os.environ['TMPDIR'])/'candidate.lsrk'
    path.write_text(join(P('modules').read_text().split())+tests())
    sys.exit(subprocess.call([os.environ['LASER'],'test',path]))
