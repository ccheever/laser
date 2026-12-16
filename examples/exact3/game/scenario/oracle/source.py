"""Shared records use the sibling graph directly and the same definitions in the ABI join."""
from pathlib import Path
import re

def joined(root=Path('.')):
    modules=(root/'modules').read_text().split()
    def unit(name):
        def resolve(m):
            target=(root/name).parent/m[1]
            assert target.resolve() in sources, (name,m[1])
            fields=target.read_text()
            for symbol in m[2].split(','):
                assert re.search(r'^pub (?:fn|record) '+re.escape(symbol.strip())+r'\b',fields,re.M),symbol
            return ''
        return re.sub(r'^from "([^"]+)" import (.*)$',resolve,(root/name).read_text(),flags=re.M)
    sources={(root/m).resolve() for m in modules}
    return '\n'.join(map(unit,modules))
