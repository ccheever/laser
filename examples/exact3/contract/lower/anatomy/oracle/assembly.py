from pathlib import Path
import sys
src=Path(__file__).resolve().parent.parent
root=src.parent
sys.path.insert(0,str(root/'oracle'))
import join
sys.path.pop(0)

def dependencies():
    prefix=join.library(syntax=True)
    for f in ['tables','lookup','valued']:
        prefix+='\n'+join.joined(root/'tags'/(f+'.lsrk'))
    prefix+='\n'+join.joined(root/'params/text.lsrk')
    return prefix+'\n'

def stage(work,body):
    (work/'types.lsrk').write_bytes((root/'types.lsrk').read_bytes())
    return join.import_records(dependencies()+body)
