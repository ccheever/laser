"""Rejoin a single fault and select the operations using that module."""
import os
from pathlib import Path
import re
import sys
import native
native.assemble()
name=sys.argv[1]
operations={
    'widgets':(1,2,3,21,22,25), 'activities':(2,21,22), 'watch':(3,21,22),
    'auth':(4,5,6,21,22,28,29,30), 'manifest':range(10,21),
    'policy':(7,8,9), 'patterns':(21,22,24,31,32), 'schema':(21,22,32),
    'inspect':(22,23), 'streams':(26,), 'context':(28,29,30),
}
body,*tests=Path('entries_test.lsrk').read_text().split('pub fn test_cli_entry_')
def uses(test):
    op=re.search(r'cli_mf_replay\(op: (\d+)',test)
    return not op or name not in operations or int(op[1]) in operations[name]
Path('selection_test.lsrk').write_text(body+''.join('pub fn test_cli_entry_'+t for t in tests if uses(t)))
os.execv(sys.executable,[sys.executable,'fast.py','selection'])
