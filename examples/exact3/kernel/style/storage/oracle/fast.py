"""Replay only affected tests from the mutation copy, without Cargo."""
import os
import sys
import re
from pathlib import Path
from run import code, focused
from focus import focus

name, = sys.argv[1:]
projects=['project_'+str(i) for i in range(0,291,20)]
wanted={
    'typed': ['typed'],
    'diagnostic': ['diagnostic'],
    'file': ['file'],
    'basis': ['basis'],
    'fields': ['fields','field_guard'],
    'resolved': ['resolved','resolved_guard'],
    'inherit': ['refusal',*projects],
    'patch': ['refusal',*projects],
    'domain': ['rules','refusal'],
    'relative': ['relative','full_relative'],
    'snapshot': ['bank','short_pool','offset','reject'],
}[name]
body=focused()
marker='\n// End of the replay fixtures.\n'
tests=' '.join('test_ks_storage_'+key for key in wanted)
entry=focus(body+marker,marker,tests)
assert set(re.findall(r'(?m)^fn (test_\w+)\(',entry))==set(tests.split())
path=Path(os.environ['KMUTATE_ROOT'])/'storage_fast.lsrk'
path.write_text(code()+entry)
laser=os.environ['LASER']
os.execvp(laser,[laser,'test',str(path),'--json'])
