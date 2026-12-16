"""Resolve the single explicit import in the frozen base number module."""
from pathlib import Path

def joined(paths):
    paths=list(map(Path,paths))
    sources=[]
    for path in paths:
        code=path.read_text()
        header='from "fields.lsrk" import base_Decimal, base_Width\n'
        # Snapshot 006 imports its records; input's newer copy declares them.
        if path.name=='number.lsrk' and 'base' in path.parts and code.startswith(header):
            assert path.with_name('fields.lsrk') in paths[:len(sources)]
            code=code[len(header):]
        sources.append(code)
    return '\n'.join(sources)
