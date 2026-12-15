import json
from struct import unpack_from

def lit(raw):
    if isinstance(raw, str):
        raw = raw.encode()
    return 'b"' + ''.join(chr(c) if 32 <= c < 127 and c not in (34,92)
                          else f'\\x{c:02x}' for c in raw) + '"'


def rows(oracle):
    return list(map(json.loads, (oracle / 'cases.jsonl').read_text().splitlines()))


def layout(data, cases):
    """Check private decoders, including fields that never reach printed help."""
    def fields(offset, n=1):
        return unpack_from(f'<{n}I', data, offset)
    ops = [(row, fields(row, 16)) for row, *_ in cases]
    args = [(row, fields(row, 6)) for _, op in ops
            for row in fields(op[9]+4, fields(op[9])[0])]
    op_names = ('verb summary description handler hosts engine host_optional '
                'target flags args effects progress cancellation refusals output refused')
    arg_names = 'name kind positional required help bounds'
    checks = ['pub fn test_xcli_private_layout() -> bool:']
    def check(kind, names, item):
        row, values = item
        local = 'item' + str(len(checks))
        checks.append(f'\tlet {local}=xcli_{kind}(data: XCLI_INPUT, row: {row})')
        for name, value in zip(names.split(), values):
            checks.append(f'\tif {local}.{name}!={value}: return false')
    # Each optional reference and each boolean is nonzero at least once.
    check('op', op_names, next(item for item in ops if item[1][15]))
    flagged = next((r, op) for r, op in ops if op[5] and op[6] and op[7] and fields(op[7]+4)[0])
    check('op', op_names, flagged)
    target = flagged[1][7]
    check('target', 'name required help', (target, fields(target, 3)))
    check('arg', arg_names, next(item for item in args if item[1][2] and item[1][3]))
    check('arg', arg_names, next(item for item in args if item[1][5]))
    return '\n'.join(checks + ['\treturn true'])


def render(oracle, page=True):
    cases = rows(oracle)
    data = (oracle / 'grammar.bin').read_bytes() + (oracle / 'extra.bin').read_bytes()
    total, ids = json.loads((oracle / 'summary.json').read_text())
    top = (oracle / 'top.txt').read_bytes()
    tests = [f'const XCLI_INPUT: Slice[u8]={lit(data)}', """
fn xcli_case(data: Slice[u8], row: u32, writes: bool, usage, verb: Slice[u8]) -> bool:
    if xcli_writes(data:, row:)!=writes: return false
    var dst: FixedArray[u8, 8192]=fixed_new()
    let short=xcli_usage(data:, row:, edit dst: dst.as_mut_slice().take_mut(usage.len-1))
    if short!=as_u64(usage.len): return false
    let n=xcli_usage(data:, row:, edit dst: dst.as_mut_slice().take_mut(usage.len))
    if n!=short or not dst.as_slice().eq_at(0,usage): return false
    let m=xcli_verb(data:, row:, edit dst: dst.as_mut_slice().take_mut(verb.len))
    if m!=as_u64(verb.len) or not dst.as_slice().eq_at(0,verb): return false
    return xcli_verb(data:, row:, edit dst: dst.as_mut_slice().take_mut(verb.len-1))==m
""".replace('    ', '\t')]
    tests.append(layout(data, cases))
    for i,(offset, writes, usage, verb) in enumerate(cases):
        tests.append(f'pub fn test_xcli_row_{i}() -> bool:\n'
                     f'\treturn xcli_case(data: XCLI_INPUT, row: {offset}, writes: {str(writes).lower()}, '
                     f'usage: {lit(usage)}, verb: {lit(verb)})')
    tests.append(f"""pub fn test_xcli_top() -> bool:
\tvar dst: FixedArray[u8, {len(top)}]=fixed_new()
\tlet short=xcli_top(data: XCLI_INPUT, edit dst: dst.as_mut_slice().take_mut({len(top)-1}))
\tif short!={len(top)}: return false
\tlet n=xcli_top(data: XCLI_INPUT, edit dst: dst.as_mut_slice())
\treturn n=={len(top)} and dst.as_slice().eq_at(0,{lit(top)})

pub fn test_xcli_total() -> bool:
\treturn xcli_total_bytes(XCLI_INPUT)=={total}

pub fn test_xcli_refusals() -> bool:
\tvar offsets: FixedArray[u32, {len(ids)}]=fixed_new()
\toffsets[0]=42
\tlet short=xcli_parser_refusals(data: XCLI_INPUT, edit offsets: offsets.as_mut_slice().take_mut({len(ids)-1}))
\tif short!={len(ids)} or offsets[0]!=42: return false
\tlet n=xcli_parser_refusals(data: XCLI_INPUT, edit offsets: offsets.as_mut_slice())
\tif n!=short: return false""")
    for i, name in enumerate(ids):
        tests.append(f'\tif XCLI_INPUT.read_u32_le(offsets[{i}])!={len(name)} or not '
                     f'XCLI_INPUT.eq_at(offsets[{i}]+4,{lit(name)}): return false')
    tests.append('\treturn true')
    if page:
        expected = (oracle / 'page.md').read_bytes()
        size = (oracle / 'grammar.bin').stat().st_size
        tests.append(f"""pub fn test_xcli_invalid_schema() -> bool:
\tfacets fuel
\tvar data: FixedArray[u8, {size}]=fixed_new()
\tfor i in 0..<{size}:
\t\tdata[i]=XCLI_INPUT[i]
\tlet row=XCLI_INPUT.read_u32_le(XCLI_INPUT.read_u32_le(4)+4)
\tlet schema=XCLI_INPUT.read_u32_le(row+56)
\tdata[schema+4]=33
\tvar tape: FixedArray[u32, 16384]=fixed_new()
\tvar pretty: FixedArray[u8, 32768]=fixed_new()
\tvar dst: FixedArray[u8, 1]=fixed_new()
\treturn xcli_page(data: data.as_slice(), edit tape: tape.as_mut_slice(), edit pretty: pretty.as_mut_slice(), edit dst: dst.as_mut_slice())==-2

pub fn test_xcli_page() -> bool:
\tfacets fuel
\tvar dst: FixedArray[u8, {len(expected)}]=fixed_new()
\tvar tape: FixedArray[u32, 16384]=fixed_new()
\tvar pretty: FixedArray[u8, 32768]=fixed_new()
\tlet short=xcli_page(data: XCLI_INPUT, edit tape: tape.as_mut_slice().take_mut(0), edit pretty: pretty.as_mut_slice(), edit dst: dst.as_mut_slice())
\tif short!=-1: return false
\tlet no_space=xcli_page(data: XCLI_INPUT, edit tape: tape.as_mut_slice(), edit pretty: pretty.as_mut_slice().take_mut(0), edit dst: dst.as_mut_slice())
\tif no_space!=-1: return false
\tlet required=xcli_page(data: XCLI_INPUT, edit tape: tape.as_mut_slice(), edit pretty: pretty.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut({len(expected)-1}))
\tif required!={len(expected)}: return false
\tlet n=xcli_page(data: XCLI_INPUT, edit tape: tape.as_mut_slice(), edit pretty: pretty.as_mut_slice(), edit dst: dst.as_mut_slice())
\treturn n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})""")
    return '\n'.join(tests)+'\n'
