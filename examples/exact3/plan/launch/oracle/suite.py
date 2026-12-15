"""Turn the launch_set observations into direct K calls.

Each derivation is replayed from the plan bytes Rust encoded, with the
seed flags the capture recorded, and compared on its eight counters and
the Debug text of (rows, refused). Each read-only GraphQL check is
replayed on the document Rust was given.
"""
from collections import Counter, defaultdict
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
sys.path.insert(0, str(here.parents[1]/'format/oracle'))
from replay import literal
from source import source
from fixtures import observations


def build(inputs):
    """Return the K suite, the per-test ledger and the observation counts."""
    tests = []
    counts = Counter()
    ledger = {}
    for path in sorted((inputs/'launch_set').glob('*.bin')):
        seen = ledger.setdefault(f'launch_set::{path.stem}', defaultdict(int))
        for kind, mask, raw, out, error in observations(path):
            assert not error, (path, kind)
            n = counts[kind]
            if kind == 'launch':
                assert mask < 8 and len(out) >= 32
                counts['seeded'] += bool(mask)
                tests.append(f'\npub fn test_plan_launch_{n}() -> bool:\n\tfacets no_gc, fuel\n'
                             f'\treturn plan_launch_case(data: {literal(raw)}, seeds: {mask}, '
                             f'visits: {literal(out[:32])}, expected: {literal(out[32:])})\n')
            elif kind == 'readonly':
                assert out in (b'\0', b'\1')
                tests.append(f'\npub fn test_plan_launch_readonly_{n}() -> bool:\n\tfacets no_gc, fuel\n'
                             f'\treturn plan_launch_readonly_case(doc: {literal(raw)}, expected: {str(out == b"\1").lower()})\n')
            else:
                raise AssertionError((path, kind))
            counts[kind] += 1
            seen['launch'] += 1
    helpers = (here/'replay.lsrk').read_text()
    body = source(helpers+''.join(tests))
    return body, {k: dict(v) for k, v in ledger.items()}, dict(counts)
