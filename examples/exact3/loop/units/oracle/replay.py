import json
from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s.encode())+'"'


def check(row):
    kind, arg, value = row
    if kind == 'gate':
        call = f'gate(setting: {0 if arg is None else 1+int(arg)})'
    elif kind == 'hourly_host':
        call = f'hourly_host(platform: {4294967295 if arg is None else arg})'
    elif kind in ('price','hard_over'):
        cost, budget, *rest = arg
        args = f'measured: {str(cost is not None).lower()}, value: {cost or 0}, budget: {budget or 0}'
        if kind == 'price':
            call = f'price_value({args})'
        else:
            call = f'hard_over({args}, cpu: {rest[0]}, wall: {rest[1]})'
    elif kind == 'file_unit':
        call = f'file(path: {literal(arg)})'
        value = 4294967295 if value is None else len(value.encode())
    elif kind == 'literal':
        call = f'literal(word: {literal(arg)})'
    elif kind == 'read_only_prepare':
        call = f'prepare(command: {literal(arg)})'
    else:
        assert kind in ('control','game_path')
        call = f'{kind}(path: {literal(arg)})'
    return 'lo_units_'+call+'!='+str(value).lower()


def tests(files):
    rows = sorted(set(line for f in files for line in Path(f).read_text().splitlines()))
    assert rows
    cases = [check(json.loads(row)) for row in rows]
    lines = []
    for i in range(0,len(cases),24):
        lines += [f'pub fn test_lo_unit_{i}() -> u32:', '\tfacets no_gc, fuel']
        for n, expr in enumerate(cases[i:i+24],1):
            lines.append(f'\tif {expr}: return {n}')
        lines.append('\treturn 0')
    return len(rows), '\n'.join(lines)+'\n'
