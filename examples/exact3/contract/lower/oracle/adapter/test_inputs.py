"""Check the pinned Rust cases after installing the production projections."""
import hashlib
import re
from collections import Counter


def check_inputs(tree, overlay):
    digests={}
    for package in ('contract/lower','engine/origin','contract/cli','engine/core-eval'):
        def files(root):
            return {p.relative_to(root) for p in (root/package/'tests').rglob('*.rs')}

        original=files(tree)
        if not original or original!=files(overlay):
            raise ValueError(f'{package} external Rust test inventory changed')
        for path in sorted(original):
            data=(tree/path).read_bytes()
            if data!=(overlay/path).read_bytes():
                raise ValueError(f'Changed Rust test source {path}')
            digests[str(path)]=hashlib.sha256(data).hexdigest()

    # Each inline test at this pin closes at the attribute's indentation.
    # Preserve the attribute, function signature and body in the same file.
    pattern=re.compile(r'^([ \t]*)(#\[test\].*?^\1\})',re.M|re.S)
    count=0
    for path in sorted((tree/'contract/lower/src').rglob('*.rs')):
        rel=path.relative_to(tree)
        before=path.read_bytes().decode()
        after=(overlay/rel).read_bytes().decode()
        cases=Counter(block for _,block in pattern.findall(before))
        if sum(cases.values())!=before.count('#[test]'):
            raise ValueError(f'Unrecognized inline test in {rel}')
        if cases!=Counter(block for _,block in pattern.findall(after)):
            raise ValueError(f'Changed inline test in {rel}')
        count+=sum(cases.values())
    if not count:
        raise ValueError('Missing inline tests')
    return dict(inline_lower=count,external_files=len(digests),external_sha256=digests)
