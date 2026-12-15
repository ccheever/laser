"""Read envelope.rs records and select the three-arm replay subset.

A record is: name, op, reader, admission, input, aux, then Rust's result.
op 1 decode_account, 2 decode_with_account, 3 from_plan_account,
4 decode_paged, 5 decode_with_paging, 6 from_plan_paged. A result is
status 0 (ok), 1 (format), 2 (collection refusal) or 3 (product links).
Ops 3 and 6 succeed with the frame bytes. The others succeed with the
plan's image, the declaration name, the policy (255 for none), the
paging settings, each unit and the classification.
"""
from collections import Counter
from pathlib import Path
import struct
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
from replay import literal
from source import source


def records(data):
    i = 0

    def take():
        nonlocal i
        n = struct.unpack_from('<I', data, i)[0]
        i += 4
        b = data[i:i+n]
        i += n
        return b

    while i < len(data):
        start = i
        name = take().decode()
        op, reader, admission = data[i], data[i+1], data[i+2]
        i += 3
        take()
        take()
        status = data[i]
        i += 1
        detail = 0
        if status == 0:
            if op in (3, 6):
                take()
            else:
                take(); take(); i += 1; take()
                n = struct.unpack_from('<I', data, i)[0]
                i += 4 + 8*n + 1
        elif status == 1:
            detail = struct.unpack_from('<I', data, i)[0]
            i += 20
        elif status == 2:
            take()
            detail = struct.unpack_from('<I', data, i)[0]
            i += 4
            take()
            i += 20
        elif status == 3:
            take()
        else:
            raise ValueError(f'{name}: status {status}')
        yield name, op, status, detail, data[start:i]


def stats(data):
    counts = Counter()
    for name, op, status, _, _ in records(data):
        counts[f'op{op}'] += 1
        counts[('ok', 'format', 'refused', 'links')[status]] += 1
    counts['cases'] = sum(counts[f'op{k}'] for k in range(1, 7))
    return dict(counts)


def subset(data):
    """The first record of each op, outcome and refusal or error for the three arms."""
    seen = set()
    for name, op, status, detail, raw in records(data):
        key = (op, status, detail)
        if key not in seen:
            seen.add(key)
            yield name, raw


def build(data):
    helpers = (here/'envelope.lsrk').read_text()
    tests = [f'\n// {name}\npub fn test_plan_envelope_{k}() -> bool:\n\tfacets no_gc, fuel\n'
             f'\treturn plan_envelope_fixed(record: {literal(raw)})==0\n'
             for k, (name, raw) in enumerate(subset(data))]
    return source(helpers+''.join(tests)), len(tests)


if __name__ == '__main__':
    data = Path(sys.argv[1]).read_bytes()
    print(stats(data))
    print(sum(1 for _ in subset(data)), 'in the subset')
