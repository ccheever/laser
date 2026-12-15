"""Select a failing witness quickly, with the full test as fallback.

For each vector family, take the exact replay calls from the full test
and the transitive closure of their named declarations. Check the
unmutated subset on all three arms before using it. Never accept a
compiler error or an empty suite as proof.
"""
import re
import subprocess
import os

families = {
    'scan': 'text-scan magic',
    'list': 'operand-limit object list-version list-name list-count list-object list-index',
    'opcode': 'list-arity',
    'malformed': 'list-display',
    'scalars': 'list-scalar',
    'layout': 'layout-lines layout-bytes layout-round layout-escape layout-pixels',
    'base64': 'padding',
    'reply': 'surrogate pair array frame',
    'causes': 'causes extent',
    'context': 'composite save style dash transform path rect',
    'error': 'message',
    'matrix': 'matrix inverse',
    'metrics': 'baseline',
    'text': 'estimate squeeze',
    'image': 'pixels',
    'outline': 'rectangle through',
    'opposite': 'opposite',
    'images': 'image-resume pending release subscription zero-image',
    'font': 'units family bold font-size',
    'angle': 'sweep-angles',
    'detached': 'path-append path-radius',
    'gradient': 'gradient',
    'pattern': 'pattern seal',
    'trig': 'limb',
    'curve': 'radius-sign tangent collinear corner mirror',
    'svg': 'reflect arc-end svg-number',
    'array': 'array-empty array-width array-height',
    'draw': 'draw-target draw-negative',
    'put': 'pixel-order pixel-dirty',
    'position': 'host-position',
    'color': 'wide-link alpha-byte',
    'serialize': 'hex-digit alpha-places',
    'convert': 'to-p3 to-srgb',
    'spacing': 'spacing-ex font-dedupe',
    'attribute': 'text-word',
    'raw': 'raw-finite measure-letter',
    'write': 'append iterator writer-ops writer-capacity',
}
family = {name: k for k, names in families.items() for name in names.split()}


def subset(k, kind, extras=()):
    kinds = [kind] if isinstance(kind, str) else kind
    roots = ['canvas_replay_' + item for item in kinds]
    kind = '_'.join(kinds)
    calls = [line for line in k.splitlines()
             if line.startswith(tuple('\tif not ' + root + '(' for root in roots))]
    assert calls or (not kinds and extras), kind
    prefix = k.split('@export_abi\nfn test_canvas_vectors_0()')[0]
    pattern = r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+)'
    starts = list(re.finditer(pattern, prefix, re.MULTILINE))
    definitions = {}
    for i, m in enumerate(starts):
        end = starts[i + 1].start() if i + 1 < len(starts) else len(prefix)
        assert m[1] not in definitions, m[1]
        definitions[m[1]] = prefix[m.start():end]
    private = 'test_canvas_private_' + kind
    if private in definitions:
        extras = list(extras) + [private]
    needed = set()
    stack = roots + list(extras)
    while stack:
        name = stack.pop()
        if name in needed or name not in definitions:
            continue
        needed.add(name)
        stack.extend(re.findall(r'\b\w+\b', definitions[name]))
    assert all(name in needed for name in extras)
    code = ''.join(body for name, body in definitions.items() if name in needed)
    for i in range(0, len(calls), 12):
        code += f'\n@export_abi\nfn test_canvas_{kind}_{i}() -> bool:\n\tfacets no_gc, fuel\n'
        code += '\n'.join(calls[i:i + 12]) + '\n\treturn true\n'
    return code


def run(work, name, source):
    path = work / 'mutant.lsrk'
    path.write_text(source)
    p = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64'],
                       capture_output=True, text=True)
    result = p.stdout + p.stderr
    (work / (name + '.log')).write_text(result)
    return p.returncode, result


def mutations(src, work, k):
    checked = {}
    refused = []
    for line in (src / 'oracle/mutations.tsv').read_text().splitlines():
        name, old, new = line.split('\t')
        assert old in k and old != new, name
        kind = family.get(name)
        if kind and kind not in checked:
            code = subset(k, kind)
            rc, result = run(work, 'original-' + kind, code)
            checked[kind] = code if not rc and re.search(r'([1-9]\d*)/\1 passed', result) else k
        code = checked.get(kind, k)
        # The changed declaration must be the one in the full program.
        if old not in code or subset_if_needed(k.replace(old, new, 1), kind, code == k) != code.replace(old, new, 1):
            code = k
        rc, result = run(work, name, code.replace(old, new, 1))
        if code != k and (not rc or 'FAIL test_canvas' not in result):
            rc, result = run(work, name, k.replace(old, new, 1))
        if not rc or 'FAIL test_canvas' not in result:
            raise SystemExit(name + ' did not produce a failing test\n' + result[:800])
        refused.append(name)
        print(name, 'refused', flush=True)
    return refused


def subset_if_needed(code, kind, full):
    return code if full else subset(code, kind)
