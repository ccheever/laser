"""Build independent source mutants together. Share unchanged K functions."""
import re
from pathlib import Path


def variants(src, mutations):
    header = '@export_abi\npub fn ca_run('
    prefix, rest = src.split(header)
    marker = header + rest.split('\n', 2)[0] + '\n' + rest.split('\n', 2)[1]
    blocks = re.split(r'(?m)(?=^fn ca_\w+\()', prefix)
    functions = blocks[1:] + ['fn ca_run(' + rest]
    names = [re.match(r'fn (ca_\w+)', s)[1] for s in functions]
    assert len(names) == len(set(names))
    main = marker
    clones = []
    pattern = re.compile(r'\b(ca_\w+)(?=\()')
    for index, (a, b) in enumerate(mutations, start=1):
        assert a in src, a
        changed = src.replace(a, b, 1)
        front, back = changed.split(header)
        parts = re.split(r'(?m)(?=^fn ca_\w+\()', front)
        assert parts[0] == blocks[0]
        # A block may end with the next module's top-level constants.
        # The originals remain in src. Clone only function declarations.
        assert re.findall(r'(?m)^const .*', changed) == re.findall(r'(?m)^const .*', src)
        parts = parts[1:] + ['fn ca_run(' + back]
        assert len(parts) == len(functions)
        affected = {n for n, x, y in zip(names, functions, parts) if x != y}
        assert affected
        while True:
            added = {n for n, s in zip(names, parts) if affected.intersection(pattern.findall(s))}
            if not added.difference(affected):
                break
            affected.update(added)
        assert 'ca_run' in affected
        for n, s in zip(names, parts):
            if n in affected:
                s = re.split(r'(?m)^const ', s, maxsplit=1)[0]
                clones.append(pattern.sub(lambda m: m[1]+f'_seed{index}' if m[1] in affected else m[1], s))
        main += f'\n  if op/1000=={index}: return ca_run_seed{index}(op: op%1000, x:, edit w:, edit d:)'
    return src.replace(marker, '\n'.join(clones) + '\n' + main)
