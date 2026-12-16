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
    return base + (HERE/'division.lsrk').read_text() + test('division', data)


def nan(tsv):
    words = [int(x,16) for x in tsv.split()]
    assert len(words)==512
    source = (HERE.parents[1]/'vendor/engine/core-eval/numbers.lsrk').read_text()
    base = select(source,['ce_held_bits'])
    return base + (HERE/'nan.lsrk').read_text() + test('nan',struct.pack('<512Q',*words))
