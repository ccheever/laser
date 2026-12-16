"""Supply the lead's shared units once in the standalone keys replay."""
from pathlib import Path
import re
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group
from join import linked_source

base_source=group.source

def source(directory):
    shared=directory.parent/'shared'
    units=[linked_source(shared/(name+'.lsrk')) for name in ('registered','binding','slots')]
    return re.sub(r'^from .*','', '\n'.join(units),flags=re.M)+'\n'+base_source(directory)

if __name__=='__main__':
    group.source=source
    group.main(sys.argv[1])
