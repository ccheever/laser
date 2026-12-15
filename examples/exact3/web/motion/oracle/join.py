"""Fixed order, with only the reachable declarations from the vendor tree."""
from pathlib import Path
import re

DECL = re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)', re.M)
LOCAL = 'codec session spring transitions engine holds diagnostics programs gesture relations contacts recognizers lib abi'


def source():
    v = Path("vendor/motion")
    files = [v/'vendor/base/text']
    files += [v/'vendor/num'/f for f in "records decimal writer lib digits text utf8".split()]
    files += [v/'vendor/color'/f for f in (v/'vendor/color/join').read_text().split()]
    files += sorted(Path('vendor/base/libm').glob('*.lsrk'))
    files += [v/f for f in "types wasm_runtime velocity word easing math spring property transition parse animation engine_clock engine_first_frame engine_slots engine_index engine_links engine engine_hold gesture_mod gesture_types gesture_program gesture_dsl gesture_commit gesture_arena_mod gesture_arena_step".split()]
    local = '\n'.join(Path(f+'.lsrk').read_text() for f in LOCAL.split())+'\n'
    blocks = {}
    keep = set()
    for path in files:
        body = path.with_suffix('.lsrk').read_text()
        decls = list(DECL.finditer(body))
        for i, d in enumerate(decls):
            name = d[1]
            assert name not in blocks, (path, name)
            end = decls[i+1].start() if i+1<len(decls) else len(body)
            blocks[name] = body[d.start():end]
            if path.name == 'types':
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
