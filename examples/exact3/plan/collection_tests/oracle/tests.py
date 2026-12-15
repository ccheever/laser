"""Read capture.rs records, frame them for drive.rs and select the three-arm subset.

A record is the account layout (../../account/oracle/envelopes.py): name,
op, reader, admission, input, aux, then Rust's result. Op 7 is a
collection decode, op 8 an encode (input the plan, aux the declarations)
and op 10 an ordinary Plan decode. An op 7 success carries the opened
plan; an op 8 or 10 success carries the frame or the plan image. A
failure of op 7 or 8 ends with Rust's Display text and the label count
and strings of a nested plan error; op 10 records only the plan error.
"""
from collections import Counter
from pathlib import Path
import struct
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
from replay import literal
from source import source

FILES = ('collection', 'served_extended', 'collection_add_id', 'collection_allocation',
         'collection_allocation_ignored')


def records(data):
    i = 0

    def take():
        nonlocal i
        n = struct.unpack_from('<I', data, i)[0]
        i += 4+n
        return data[i-n:i]

    while i < len(data):
        start = i
        name = take().decode()
        op, reader, admission = data[i:i+3]
        i += 3
        take()
        take()
        status = data[i]
        i += 1
        detail = 0
        if status == 0:
            if op == 7:
                take(); take(); i += 1; take()
                n = struct.unpack_from('<I', data, i)[0]
                i += 4+8*n+1
            else:
                take()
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
        if status and op != 10:
            take()
            n = data[i]
            i += 1
            for _ in range(n):
                take()
        yield name, op, status, detail, data[start:i]


def gather(work):
    """Every record in harvest order, and the framed file drive.rs reads."""
    rows = []
    for f in FILES:
        rows.extend(records((work/(f+'.bin')).read_bytes()))
    with (work/'records.bin').open('wb') as out:
        for row in rows:
            out.write(struct.pack('<I', len(row[4]))+row[4])
    return rows


def stats(rows):
    counts = Counter()
    for name, op, status, _, _ in rows:
        counts[f'op{op}'] += 1
        counts[('ok', 'format', 'refused', 'links')[status]] += 1
    counts['cases'] = len(rows)
    counts['tests'] = len({name for name, *_ in rows})
    return dict(sorted(counts.items()))


def subset(rows, limit=12000):
    """The first small record of each op, outcome and refusal or error."""
    seen = set()
    for name, op, status, detail, raw in rows:
        key = (op, status, detail)
        if key not in seen and len(raw) <= limit:
            seen.add(key)
            yield name, raw


def build(rows):
    helpers = (here.parents[1]/'account/oracle/envelope.lsrk').read_text()+(here/'replay.lsrk').read_text()
    tests = [f'\n// {name}\npub fn test_plan_ctest_{k}() -> bool:\n\tfacets no_gc, fuel\n'
             f'\treturn plan_ctest_fixed(record: {literal(raw)})==0\n'
             for k, (name, raw) in enumerate(subset(rows))]
    return source(helpers+''.join(tests)), len(tests)


if __name__ == '__main__':
    rows = gather(Path(sys.argv[1]))
    print(stats(rows))
    print(sum(1 for _ in subset(rows)), 'in the subset')
