"""Use the plan owner's source order and reachable declarations."""
from pathlib import Path
import json
import re
import shutil


def select(root, files):
    blocks = {}
    owners = {}
    for rel in files:
        path = root / rel
        text = re.sub(r'(?m)^from .* import .*\n', '', path.read_text())
        if rel == 'vendor/base/digest.lsrk':
            text = re.sub(r'(?m)^(?:  )+', lambda m: '\t'*(len(m[0])//2), text)
        for block in re.split(r'(?m)(?=^(?:@export_abi\n)?(?:pub )?(?:fn|owner|const|record|sum) \w+)', text):
            m = re.match(r'(?:pub )?(?:fn|owner|const|record|sum) (\w+)', block)
            if m:
                assert m[1] not in blocks, m[1]
                blocks[m[1]] = block.replace('@export_abi\n', '')
                owners[m[1]] = rel
    keep = set()
    todo = [Path('oracle/plan.lsrk').read_text()]
    while todo:
        for name in re.findall(r'\b\w+\b', todo.pop()):
            if name in blocks and name not in keep:
                keep.add(name)
                todo.append(blocks[name])
    used = {owners[k] for k in keep}
    return '\n'.join(blocks[k] for k in blocks if k in keep) + '\n', [f for f in files if f in used]


def vendor():
    import sys
    root = Path('../../../plan').resolve()
    sys.path.insert(0, str(root / 'oracle'))
    import groups
    files = [str(p.relative_to(root)) for p in groups.sources()]
    full, selected = select(root, files)
    dest = Path('vendor/plan')
    for rel in selected:
        path = dest / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(root / rel, path)
    assert select(dest, selected)[0] == full
    Path('oracle/plan.list').write_text('\n'.join(selected) + '\n')


def kernel():
    files = Path('oracle/plan.list').read_text().splitlines()
    source, used = select(Path('vendor/plan'), files)
    assert used == files
    return source


def generate(trace):
    code = Path('oracle/plan.lsrk').read_text()
    n = 0
    for line in trace.read_text().splitlines():
        case, *row = json.loads(line)
        if case != 'plan':
            continue
        data, low, high, bad = row
        literal = ''.join('\\x%02x' % byte for byte in bytes.fromhex(data))
        expected = 0xffffffff if bad is None else bad
        code += f'\n@export_abi\nfn test_ce_inspector_plan_{n}() -> bool:\n'
        code += f'\treturn ce_geometry_decode(data:b"{literal}",low:{low},high:{high},bad:{expected})\n'
        n += 1
    return code, n


def run(work, trace):
    from replay import verify
    code, count = generate(trace)
    source = kernel()
    check = 'previous>=req.route'
    assert source.count(check) == 1
    return verify(work, 'inspector_plan', source, code, count,
                  source.replace(check, 'previous>req.route'), 'accept duplicate inspector requests')
