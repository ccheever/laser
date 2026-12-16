"""Compare verify_hybrid_with on generated APKs: unmodified Rust against the overlay.

Both copies get the same appended test module (oracle/hybrid_cases.rs); the
function under test is the original text in one and the K walk in the other.
"""
from pathlib import Path
import os, shutil, subprocess

CASES = Path('oracle/hybrid_cases.rs')

def run_cases(root, out, count, extra={}):
    tests = root/'android/tool/src/hybrid_verify_tests.rs'
    text = tests.read_text()
    if 'mod generated_cases' not in text:
        tests.write_text(text+'\n'+CASES.read_text())
    out.unlink(missing_ok=True)
    proc = subprocess.run(['cargo','test','--offline','--locked','-p','exact-android-tool','--lib','--',
        'hybrid_verify_tests::generated_cases::generated_hybrid_cases','--exact','--test-threads=1'],
        cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
        env=dict(os.environ, AT_HYBRID_OUT=str(out), AT_HYBRID_CASES=str(count), **extra))
    assert proc.returncode == 0 and '1 passed' in proc.stdout, proc.stdout[-4000:]
    return out

def reference(tree, work, count):
    root = work/'hybrid_reference'
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(tree, root, symlinks=True, ignore=shutil.ignore_patterns('.git','target','node_modules'))
    # The reference also writes the K walk vectors (AT_HYBRID_VEC).
    return run_cases(root, work/'hybrid_reference.txt', count, {'AT_HYBRID_VEC': str(work/'hybrid_walk.txt')})

def compare(tree, work, staged, count, extra={}):
    """Stream both result files; report every difference count and the first ones."""
    want = reference(tree, work, count)
    got = run_cases(staged, work/'hybrid_overlay.txt', count, extra)
    n = differ = panics = 0
    first = []
    kinds = {}
    distinct = set()
    with want.open() as a, got.open() as b:
        for x, y in zip(a, b):
            n += 1
            outcome = x.rstrip('\n').split(' ', 1)[1]
            kinds[outcome.split(' ', 1)[0]] = kinds.get(outcome.split(' ', 1)[0], 0)+1
            distinct.add(outcome[:200])
            panics += y.rstrip('\n').endswith(' panic')
            if x != y:
                differ += 1
                if len(first) < 5: first.append((x.rstrip('\n'), y.rstrip('\n')))
        assert a.readline() == b.readline() == ''
    assert n == count, (n, count)
    return dict(cases=count, differ=differ, first=first, outcomes=kinds, distinct_results=len(distinct), overlay_panics=panics)

def controls(work, staged, count, names=('at_hybrid_walk','at_hybrid_after','at_hybrid_overhead')):
    """R9: each K entry of the walk, skipped or poisoned, must change some result."""
    want = (work/'hybrid_reference.txt').open().readlines()[:count]
    caught = {}
    for name in names:
        for extra in ({}, {'AT_POISON':'1'}):
            out = run_cases(staged, work/'hybrid_control.txt', count, dict(extra, AT_SKIP=name))
            got = out.open().readlines()
            changed = sum(a != b for a, b in zip(want, got))
            key = name+('/poison' if extra else '')
            caught[key] = changed
            assert changed, ('K entry skipped without a difference', key)
    return caught

def check(tree, work, staged, count, control_count=20000):
    result = compare(tree, work, staged, count)
    assert result['differ'] == 0 and result['overlay_panics'] == 0, result
    result['skip_controls'] = controls(work, staged, min(count, control_count))
    return result

VEC = Path('oracle/hybrid_walk.vec')
# Rust texts the walk decides (verify_hybrid_with up to the DEX numbering and
# the callees it makes there). A misfiled text can only make a K vector fail.
WALK = ['hybrid APK ZIP directory is malformed', 'hybrid APK ZIP data descriptors', 'hybrid APK signature block',
    'duplicate hybrid APK entry ', 'resources.arsc must be', 'ExactResources.json must be uncompressed',
    'unsupported Android APK resource ', r'(?s).+ must be stored uncompressed', r'(?s).+ is empty( \(violates P9\))?$',
    r'assets/ExactModules\.json must be nonempty', 'release hybrid APK carries', 'native library must be an ELF64',
    'native library has no PT_LOAD', 'PT_LOAD #', 'non-world APK leaked (lib/|assets/world)', r'(?s).+ contains raw WGSL marker',
    'unexpected shader bundle entry', 'unexpected asset bundle entry', 'bundled (image|video|font) asset', 'unexpected hybrid APK entry',
    'hybrid APK has more than 16', 'required hybrid APK entries are missing', 'hybrid APK DEX entries must be canonical']

def classify(answer):
    import re
    if answer[0] == 'ok':
        import struct
        return 3, struct.pack('<9Q', *map(int, answer[1:10]))
    assert answer[0] == 'err', answer
    text = bytes.fromhex(answer[1]).decode()
    if text.startswith('assets/app.ibc verification failed'): return 4, b''
    if text.startswith('assets/font-stacks.json is not valid JSON') or text == 'assets/font-stacks.json must be a JSON object': return 5, b''
    if any(re.match(p, text) for p in WALK): return 1, text.encode()
    return 2, b''

def harvest(work):
    """Write the walk vectors from the reference run (oracle/hybrid_cases.rs, AT_HYBRID_VEC)."""
    rows = []
    for line in (work/'hybrid_walk.txt').read_text().splitlines():
        n, apk, world, clear, start, end, count, *answer = line.split(' ')
        kind, want = classify(answer)
        if start == '-': start, end, count = '0', '0', str(0xffffffff)
        rows.append(' '.join([n, apk, world, clear, start, end, count, str(kind), want.hex() or '-']))
    return '\n'.join(rows)+'\n'

def replay(literal):
    for line in VEC.read_text().splitlines():
        n, apk, world, clear, start, end, count, kind, want = line.split(' ')
        w = b'' if world == '-' else bytes.fromhex(world)
        yield ('pub fn test_walk_%s() -> bool:\n\treturn tv_walk(apk: %s,start: %s,end: %s,count: %s,world: %s,has_world: %s,cleartext: %s,kind: %s,want: %s)\n'
            % (n, literal(bytes.fromhex(apk)), start, end, count, literal(w), 'true' if world != '-' else 'false',
               'true' if clear == '1' else 'false', kind, literal(b'' if want == '-' else bytes.fromhex(want))))
