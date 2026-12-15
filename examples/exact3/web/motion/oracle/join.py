"""Fixed order, with only the reachable declarations from the vendor tree."""
from pathlib import Path
import re

DECL = re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)', re.M)
LOCAL = 'codec session spring transitions engine holds diagnostics programs gesture relations contacts recognizers lib abi'


def source():
    v = Path("vendor/motion")
    files = [Path('vendor/base/libm')/Path(f).name if f.startswith('vendor/base/libm/')
             else v/f for f in (v/'join').read_text().split()]
    local = '\n'.join(Path(f+'.lsrk').read_text() for f in LOCAL.split())+'\n'
    blocks = {}
    keep = set()
    for path in files:
        body = path.with_suffix('.lsrk').read_text()
        decls = list(DECL.finditer(body))
        for i, d in enumerate(decls):
            name = d[1]
            # Color math callbacks come from transitions.lsrk, backed by
            # base/libm. Keep only the shared angle constant from trig.
            if path.parent.name == 'color' and path.stem in ('math','trig') and name != 'COLOR_PI':
                continue
            assert name not in blocks, (path, name)
            end = decls[i+1].start() if i+1<len(decls) else len(body)
            blocks[name] = body[d.start():end]
            if path.stem == 'types':
                keep.add(name)
    todo = list(keep) + re.findall(r'\b\w+\b', local)
    seen = set()
    while todo:
        key = todo.pop()
        if key in seen or key not in blocks:
            continue
        seen.add(key)
        todo.extend(re.findall(r'\b\w+\b', blocks[key]))
    joined = '\n'.join(body for name, body in blocks.items() if name in seen)+'\n'+local
    names = DECL.findall(joined)
    assert len(set(names)) == len(names), 'duplicate K declaration'
    return joined


if __name__ == '__main__':
    print(source(), end='')
