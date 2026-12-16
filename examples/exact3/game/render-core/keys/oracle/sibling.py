"""Test actual sibling imports in addition to the production join."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

def sibling(group):
    root=group.parent
    sys.path.insert(0,str(root/'oracle'))
    from test_report import OPTIONS, validate
    work=Path(tempfile.mkdtemp(prefix='keys_imports.',dir=os.environ['CARGO_TARGET_DIR']))
    for path in [root/'types.lsrk',group/'keyed.lsrk',*(root/'shared'/f for f in ('registered.lsrk','slots.lsrk','binding.lsrk'))]:
        shutil.copyfile(path, work/path.name)
    text=(group/'oracle/replay.lsrk').read_text()
    start=text.index('pub fn test_rc_keys_registration_snapshot')
    end=text.index('pub fn test_rc_keys_ranges')
    (work/'imports.lsrk').write_text('''from "registered.lsrk" import RcRegistrationState, RcUniformState, rc_registration_new, rc_registration_set
from "binding.lsrk" import rc_uniform_new, rc_uniform_publish
from "slots.lsrk" import RcSlotTable, rc_slots_new
from "keyed.lsrk" import rc_keys_snapshot

'''+text[start:end])
    result=subprocess.check_output([os.environ['LASER'],'test','imports.lsrk',*OPTIONS],
        cwd=work,text=True,env=dict(os.environ,TMPDIR=str(work)))
    return validate(result,'imports.lsrk')

if __name__=='__main__':
    sibling(Path.cwd())
