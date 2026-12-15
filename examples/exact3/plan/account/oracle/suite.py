"""Turn the corpus oracle's records into direct K calls.

Each record is one plan Rust encoded, either compiled from an app or a
variant of one, with Rust's needs_account_classification, account_call
and resource_sources.
"""
from collections import Counter
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
from replay import literal
from source import source


def records(path):
    data = path.read_bytes()
    i = 0

    def take():
        nonlocal i
        n = int.from_bytes(data[i:i+4], 'little')
        i += 4
        if n == 0xffffffff:
            return None
        b = data[i:i+n]
        i += n
        return b
    while i < len(data):
        name = take().decode()
        plan = take()
        needs = data[i]
        i += 1
        call = take()
        n = int.from_bytes(data[i:i+4], 'little')
        i += 4
        sources = data[i:i+2*n]
        i += 2*n
        yield name, plan, needs, call, sources


def build(corpus):
    tests = []
    counts = Counter()
    for k, (name, plan, needs, call, sources) in enumerate(records(corpus)):
        counts['plans'] += 1
        counts['variants'] += '#' in name
        counts['needs'] += needs
        counts['calls'] += call is not None
        counts['scoped'] += any(sources[j] >= 2 for j in range(0, len(sources), 2))
        tests.append(f'\n// {name}\npub fn test_plan_account_{k}() -> bool:\n\tfacets no_gc, fuel\n'
                     f'\treturn plan_account_case(data: {literal(plan)}, needs: {str(bool(needs)).lower()}, '
                     f'has_call: {str(call is not None).lower()}, call: {literal(call or b"")}, sources: {literal(sources)})\n')
    helpers = (here/'replay.lsrk').read_text()
    return source(helpers+''.join(tests)), dict(counts)


if __name__ == '__main__':
    body, counts = build(Path(sys.argv[1]))
    Path(sys.argv[2]).write_text(body)
    print(counts)
