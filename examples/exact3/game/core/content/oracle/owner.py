"""Use the lead's source projection for a native owner with executable providers."""
import os, re, sys
from pathlib import Path
group = Path(os.environ['GROUP'])
sys.path.insert(0, str(group.parent/'oracle'))
from shared import directory, internal
from base.maker_provider import source as operations
from base.seal_provider import source as hashing

src = ''.join(internal(directory/f'{name}.lsrk') for name in ('arguments','payload','seal','maker'))
src += hashing(group.parent) + re.sub('^from .*\n', '', operations(group.parent), flags=re.M)
print(src.replace('@export_abi\n','').replace('pub fn ','fn ').replace('pub record ','record '), end='')
