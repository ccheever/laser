"""Select a failing witness quickly, with the full test as fallback.

For each vector family, take the exact replay calls from the full test
and the transitive closure of their named declarations. Check the
unmutated subset on all three arms before using it. Never accept a
compiler error or an empty suite as proof.
"""
from concurrent.futures import ThreadPoolExecutor
import re
import subprocess
import os

families = {
    'path_error': 'path-error-index path-error-count',
    'estimate_raw': 'a7_descent',
    'scan': 'text-scan magic',
    'list': 'n_list_neg operand-limit object list-version list-name list-count list-object list-index',
    'opcode': 'list-arity',
    'malformed': 'list-display',
    'scalars': 'list-scalar',
    'layout': 'layout-lines layout-bytes layout-round layout-escape layout-pixels',
    'base64': 'padding',
    'reply': 'n_hex_plus a6_formfeed surrogate pair array frame',
    'causes': 'frame-default causes extent',
    'getter': 'getter-offset',
    'context': 'pen-width pen-dash pen-quality composite save style dash transform path rect',
    'error': 'message',
    'matrix': 'matrix inverse',
    'metrics': 'baseline',
    'text': 'estimate squeeze',
    'image': 'pixels',
    'outline': 'a1_move_count rectangle through',
    'opposite': 'opposite',
    'images': 'image-key image-resume pending release subscription zero-image',
    'font': 'n_weight_lo units family bold font-size',
    'angle': 'sweep-angles',
    'detached': 'snapshot-copy path-append path-radius path-rule',
    'gradient': 'gradient',
    'pattern': 'pattern seal c_wrap',
    'trig': 'rotation-sine',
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
    if kinds:
        extras = list(extras) + [name for name in definitions
                                 if name == private or name.startswith(private + '_')]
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
    directory = work / name
    directory.mkdir(exist_ok=True)
    path = directory / 'mutant.lsrk'
    path.write_text(source)
    p = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64'],
                       capture_output=True, text=True)
    result = p.stdout + p.stderr
    (work / (name + '.log')).write_text(result)
    return p.returncode, result


def mutations(src, work, k):
    cut = k.index('@export_abi\nfn test_canvas_vectors_0()')
    k = k[:cut] + (src / 'oracle/private.lsrk').read_text() + '\n' + k[cut:]
    groups = {}
    names = []
    for line in (src / 'oracle/mutations.tsv').read_text().splitlines():
        name, old, new = line.split('\t')
        assert old in k and old != new and name not in names, name
        groups.setdefault(family.get(name), []).append((name, old, new))
        names.append(name)
    # Each family has an independent baseline and each run has its own
    # directory. Leave parallelism opt-in on shared machines.
    workers = min(4, int(os.environ.get('CANVAS_MUTATION_JOBS', '1')))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        jobs = [pool.submit(check_family, work, k, kind, changes)
                for kind, changes in groups.items()]
        for job in jobs:
            job.result()
    return names


def check_family(work, k, kind, changes):
    original = k
    if kind:
        baseline = subset(k, kind)
        rc, result = run(work, 'original-' + kind, baseline)
        if not rc and re.search(r'([1-9]\d*)/\1 passed', result):
            original = baseline
    for name, old, new in changes:
        code = original
        # The changed declaration must be the one in the full program.
        if old not in code or subset_if_needed(k.replace(old, new, 1), kind, code == k) != code.replace(old, new, 1):
            code = k
        rc, result = run(work, name, code.replace(old, new, 1))
        if code != k and (not rc or 'FAIL test_canvas' not in result):
            rc, result = run(work, name, k.replace(old, new, 1))
        if not rc or 'FAIL test_canvas' not in result:
            raise SystemExit(name + ' did not produce a failing test\n' + result[:800])
        print(name, 'refused', flush=True)


def subset_if_needed(code, kind, full):
    return code if full else subset(code, kind)
