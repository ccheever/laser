"""Add the production shared dependencies to the isolated group build."""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path.cwd().parent/'oracle'))
import group
from join import linked_source

base_source = group.source

def source(directory):
    providers = [directory.parent/'shared/payload.lsrk', directory.parent/'shared/registered.lsrk', directory.parent/'shared/slots.lsrk']
    return re.sub('^from .*', '', '\n'.join(map(linked_source, providers)), flags=re.M) + '\n' + base_source(directory)

if __name__=='__main__':
    group.source = source
    group.main(sys.argv[1])
