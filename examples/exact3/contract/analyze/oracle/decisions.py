"""White-box boundary tests for single-line K decisions.

The fixtures supply values at the comparison inputs (including results
of lookups). Extract the guard from the current checkout, substitute the
fixture inputs, and let Laser execute the actual decision in a unit test.
The branch body and the computations of the inputs are outside this test.
"""
import json
from pathlib import Path
import re


def guard(line):
    line = line.strip()
    m = re.match(r'(?:else if|if|while) (.*)', line)
    if not m:
        if line.startswith('return '):
            return line[7:]
        return line.split('=', 1)[1]
    expr = m[1]
    depth = 0
    for token in re.finditer(r'"(?:\\.|[^"\\])*"|[():]',expr):
        t = token[0]
        if t == ':' and depth == 0:
            return expr[:token.start()]
        depth += (t=='(') - (t==')')
    raise ValueError(line)


def decision(line, inputs, rows):
    predicate = guard(line)
    # Match a given lookup as one unit, even if its arguments are
    # themselves among the input names.
    names = sorted(inputs, key=len, reverse=True)
    pattern = re.compile(r'(?<!\w)(?:'+'|'.join(map(re.escape,names))+r')(?!\w)')
    body = ''
    for j, row in enumerate(rows):
        expect, *values = row
        bindings = {}
        for k, (name, value) in enumerate(zip(inputs,values)):
            var = f'v{j}_{k}'
            if type(value) == bool:
                lit, ty = str(value).lower(), 'bool'
            else:
                lit, ty = str(value), 'u64' if name in ('input','workspace','output') else 'u32'
            if any(r[k+1] < 0 for r in rows):
                ty = 'i64'
            body += f'  let {var}: {ty}={lit}\n'
            bindings[name] = var
        expr = pattern.sub(lambda m: bindings[m[0]], predicate)
        body += '  if '+('not ' if expect else '')+'('+expr+'): return false\n'
    return body+'  return true\n'


def tests():
    result = ''
    for row in Path('oracle/decisions.jsonl').read_text().splitlines():
        file, number, inputs, rows = json.loads(row)
        source = Path(file+'.lsrk').read_text().splitlines()
        body = decision(source[number-1], inputs, rows)
        result += f'\npub fn test_guard_{file}_{number}() -> bool:\n  facets no_gc, fuel\n'+body
    return result


def private():
    return (Path('oracle/refusal.lsrk').read_text()
            + Path('oracle/units.lsrk').read_text()).expandtabs(2) + tests()
