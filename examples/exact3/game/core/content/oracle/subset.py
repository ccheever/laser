"""Select the declarations referenced by isolated K regression tests."""
import re


def select(src, cases):
    blocks = {}
    pattern = r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+).*\n(?:[\t ].*\n|\n|//.*\n)*'
    for match in re.finditer(pattern, src, re.M):
        assert match[1] not in blocks
        blocks[match[1]] = match[0]
    used = set()
    pending = set(re.findall(r'\w+', cases))
    while pending:
        name = pending.pop()
        if name in blocks and name not in used:
            used.add(name)
            pending.update(re.findall(r'\w+',blocks[name]))
    return ''.join(block for name,block in blocks.items() if name in used)
