"""Supply the registration provider missing in the lead's standalone spatial recipe."""
from pathlib import Path
import os
import sys

root=Path(os.environ.get('RC_SPATIAL_PARENT',Path(__file__).resolve().parents[2]))
sys.path.insert(0,str(root/'oracle'))
import group
from join import linked_source

base=group.source
def supplied(text):
    if 'pub record RcRegistrationState:' in text:
        return text
    return linked_source(root/'shared/registered.lsrk')+'\n'+text

def source(directory):
    return supplied(base(directory))

if __name__=='__main__':
    group.source=source
    if sys.argv[1]=='replay':
        import sweep
        sweep.text=lambda:source(Path.cwd())
        sweep.replay()
    else:
        group.main(sys.argv[1])
