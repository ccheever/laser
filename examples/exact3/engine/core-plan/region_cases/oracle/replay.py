"""Select declarations from the lead's join without changing their bodies."""
from pathlib import Path
import re
import struct

from session.oracle.source import implementation

HERE = Path(__file__).resolve().parent


def select(source, roots):
    names = {}
    for match in re.finditer(r'^(?:pub )?(?:fn|record|const) (\w+)[^\n]*(?:\n[ \t]+[^\n]*)*', source, re.M):
        name = match[1]
        assert name not in names, name
        names[name] = match[0]
    needed = set()
    stack = list(roots)
    while stack:
        name = stack.pop()
        if name in needed:
            continue
        needed.add(name)
        stack.extend(set(re.findall(r'\b\w+\b', names[name])).intersection(names))
    return '\n\n'.join(body for name, body in names.items() if name in needed) + '\n'


def test(name, data):
    literal = ''.join(f'\\x{x:02x}' for x in data)
    return f'''
pub fn test_cp_region_cases_{name}() -> u32:
\tfacets no_gc, fuel
\treturn cp_region_cases_{name}(b"{literal}")
'''


def corrupted(name, row, changes):
    # Check the checker. It must distinguish a corrupted golden from a
    # successful run, including which observation was different.
    tests = ''
    for at,status in changes:
        altered = bytearray(row)
        altered[at] ^= 1
        src = test(name,altered).replace(f'test_cp_region_cases_{name}(',
                                         f'test_cp_region_cases_{name}_bad_{at}(')
        tests += src.replace('return cp_region_cases_', 'let result=cp_region_cases_') + (
            f'\tif result!={status}: return 1\n\treturn 0\n')
    return tests


def division(tsv):
    first, *turns = tsv.splitlines()
    start, left, right, text = first.split('\t')
    assert start == 'start' and text == '3.5'
    assert len(turns) == 18
    data = bytearray(struct.pack('<QQ', int(left), int(right)))
    for turn in turns:
        code, *fields, text = turn.split('\t')
        data.extend(struct.pack('<I13Q', len(code)//2, *map(int, fields)))
        data.extend(bytes.fromhex(code))
    base = select(implementation(), ['cp_session_roots', 'cp_session_derive_turn'])
    return base + (HERE/'division.lsrk').read_text() + test('division', data) + corrupted(
        'division',data[:124+len(turns[0].split('\t')[0])//2],[(76,2),(84,3),(92,4),(100,5)])


def nan(tsv, plan=HERE.parents[1]):
    words = [int(x,16) for x in tsv.split()]
    assert len(words)==512
    source = (plan/'vendor/engine/core-eval/numbers.lsrk').read_text()
    base = select(source,['ce_held_bits'])
    return base + (HERE/'nan.lsrk').read_text() + test('nan',struct.pack('<512Q',*words)) + corrupted(
        'nan',struct.pack('<32Q',*words[:32]),[(8,3)])


def steps(tsv):
    base = select(implementation(), ['ce_lower'])
    code = base + (HERE/'steps.lsrk').read_text()
    batch = bytearray()
    total = 0
    rows = tsv.splitlines()
    for i, line in enumerate(rows):
        raw,words = line.split('\t')
        data = bytes.fromhex(raw)
        n = len(words)//24
        assert len(words)==24*n and n<=256
        total += n
        batch.extend(struct.pack('<II',len(data),n))
        batch.extend(data)
        for j in range(0,len(words),24):
            batch.extend(struct.pack('<IQ',int(words[j:j+8],16),int(words[j+8:j+24],16)))
        if i==0:
            start = 8+len(data)
            code += corrupted('steps',batch,[(4,1),(start,2),(start+4,3)])
        if len(batch)>=8000 or i+1==len(rows):
            code += test('steps',batch).replace('test_cp_region_cases_steps(',f'test_cp_region_cases_steps_{i}(')
            batch.clear()
    assert total and not batch
    return code, total
