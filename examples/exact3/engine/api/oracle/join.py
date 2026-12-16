"""Assemble the same K program on BSD and GNU hosts."""
from pathlib import Path
import sys

def join():
    tables=['inventory_tests.lsrk','receiver_tests.lsrk']
    for name in Path('order').read_text().splitlines()+['shared_tests.lsrk']+tables+sorted(Path('tests').glob('*.lsrk')):
        for line in Path(name).read_text().splitlines():
            if line.startswith('from '): continue
            prefix=len(line)-len(line.lstrip(' \t'))
            indent=len(line[:prefix].expandtabs(2))
            yield '\t'*(indent//2)+' '*(indent%2)+line[prefix:]+'\n'
        if name in tables: yield '\n'

if __name__=='__main__':
    Path(sys.argv[1]).write_text(''.join(join()))
