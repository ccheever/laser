"""Join source files, optionally selecting one complete vendored declaration."""
from pathlib import Path
import re

def unit(spec):
    path,_,name=spec.partition('#')
    source=Path(path).read_text()
    # The shared digest uses two-space indentation. A joined source
    # requires one style throughout. Keep the snapshot bytes intact.
    if path=="vendor/base/007/digest.lsrk":
        source=re.sub(r"(?m)^(?:  )+",lambda m:"\t"*(len(m[0])//2),source)
    if path=="vendor/base/007/number.lsrk":
        # fields.lsrk precedes this file in the joined source.
        line,source=source.split("\n",1)
        assert line=='from "fields.lsrk" import base_Decimal, base_Width'
    if not name:
        return source
    # The evaluator locale helper needs ce_rem. Its other expression
    # handlers pull in the entire evaluator and its private state.
    assert path.startswith('vendor/')
    start=re.search(r'(?m)^(?:pub )?(?:fn|const) '+re.escape(name)+r'[( :]',source)
    assert start, spec
    lines=source[start.start():].splitlines(keepends=True)
    end=next((i for i,line in enumerate(lines[1:],1) if line.strip() and not line.startswith((' ','\t'))),len(lines))
    return ''.join(lines[:end])

def join(paths):
    return ''.join(unit(path)+'\n' for path in paths)

def owner_source():
    decoder='vendor/engine/core-eval/strings.lsrk#'
    return join([decoder+name for name in ('CE_BAD','ce_width','ce_scalar','ce_valid')]+
                ['types.lsrk','due.lsrk','tickets.lsrk','charges.lsrk','owner.lsrk'])
