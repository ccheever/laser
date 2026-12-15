"""Join source files, optionally selecting one complete vendored declaration."""
from pathlib import Path
import re

def unit(spec):
    path,_,name=spec.partition('#')
    source=Path(path).read_text()
    if not name:
        return source
    # The evaluator locale helper needs ce_rem. Its other expression
    # handlers pull in the entire evaluator and its private state.
    assert path.startswith('vendor/')
    start=re.search(r'(?m)^(?:pub )?fn '+re.escape(name)+r'\(',source)
    assert start, spec
    lines=source[start.start():].splitlines(keepends=True)
    end=next((i for i,line in enumerate(lines[1:],1) if line.strip() and not line.startswith((' ','\t'))),len(lines))
    return ''.join(lines[:end])

def join(paths):
    return ''.join(unit(path)+'\n' for path in paths)
