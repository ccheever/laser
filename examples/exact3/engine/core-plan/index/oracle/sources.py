from pathlib import Path
from trace import join
from schema import imported_owner


def inline(path):
    return '\n'.join(line for line in Path(path).read_text().splitlines()
                     if not line.startswith('from "')) + '\n'


def body(narrow=False):
    source = join()
    first = source.index('// Local capacity rule')
    last = source.index('// The original tree stays valid', first)
    shared = inline('shared/index_types.lsrk') + inline('shared/index_views.lsrk')
    target = 'true' if narrow else 'false'
    binding = f'const CP_INDEX_NARROW: bool={target}\n'
    return source[:first] + shared + binding + inline('index/loans.lsrk') + source[last:]


def owner():
    return imported_owner(body()) + Path('index/owner.lsrk').read_text()


def charges(data):
    source = """
fn cp_index_construct(estimate, status, charge: u64) -> bool:
    facets no_gc, fuel
    var s=cp_index_empty()
    var saved=cp_index_empty()
    var nodes: Arena[CpIndexNode]=arena_new(0)
    var bytes: Arena[u8]=arena_new(0)
    var undo: Arena[CpIndexUndo]=arena_new(0)
    var ranges: Arena[u64]=arena_new(0)
    var msg: FixedArray[u64,10]=fixed_new()
    var ends: FixedArray[u32,1]=fixed_new()
    msg[0]=estimate
    let actual=cp_index_message(edit s:, edit saved:, edit nodes:, edit bytes:, edit undo:, edit ranges:, op: 0, key: b"", ends: ends.as_slice().take(0), edit msg: msg.as_mut_slice())
    return as_u64(actual)==status and msg[9]==charge

pub fn test_cp_index_construct() -> bool:
    facets no_gc, fuel
"""
    for line in data.splitlines():
        if line.startswith("max"):
            _, leading, viewport, expected = line.split()
            source += f'    if f64_to_bits(cp_index_max(total: 0.0, trailing: 0.0, leading: f64_from_bits({leading}), viewport: f64_from_bits({viewport})))!={expected}: return false\n'
            continue
        estimate, status, charge = line.split()
        source += f'    if not cp_index_construct(estimate: {estimate}, status: {status}, charge: {charge}): return false\n'
    return (source + '    return true\n').replace('    ', '\t')


def tests():
    from scalar import replay
    from trace import suite
    data = Path('oracle/vectors.tsv').read_text()
    trace, operations = suite(data)
    scalar, cases = replay(data)
    cases_data = Path('index/oracle/charges.tsv').read_text()
    suffix = charges(cases_data)
    for path in ('oracle/private.lsrk', 'index/oracle/refusal.lsrk', 'index/oracle/loans_test.lsrk'):
        suffix += Path(path).read_text()
    return trace + scalar + suffix, dict(operations=operations, scalars=cases,
                                         boundaries=len(cases_data.splitlines()))
