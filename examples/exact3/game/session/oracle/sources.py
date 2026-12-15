"""Resolve the single explicit import in the frozen base number module."""
from pathlib import Path

def joined(paths):
    paths=list(map(Path,paths))
    sources=[]
    for path in paths:
        code=path.read_text()
        if path==Path('vendor/base/snapshot/004/number.lsrk'):
            header='from "fields.lsrk" import base_Decimal, base_Width\n'
            assert code.startswith(header) and path.with_name('fields.lsrk') in paths[:len(sources)]
            code=code[len(header):]
        sources.append(code)
    return '\n'.join(sources)
