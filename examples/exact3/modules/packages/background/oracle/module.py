"""Join the production providers. No source tree or Cargo is needed here."""
from pathlib import Path

def joined():
    return '\n'.join(line for p in Path('order').read_text().split()
                     for line in Path(p+'.lsrk').read_text().split('\n')
                     if not line.startswith('from '))
