"""Select declarations from the lead's join without changing their bodies."""
from pathlib import Path
import re
import struct

from session.oracle.source import implementation

HERE = Path(__file__).resolve().parent


def select(source, roots):
    names = {}
    for match in re.finditer(r'^(?:pub )?(?:fn|record|const) (\w+)[^\n]*(?:\n+[ \t]+[^\n]*)*', source, re.M):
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
    base = select(implementation(), ['cp_session_roots', 'cp_session_derive_turn', 'cp_session_writes'])
    initial = bytearray(data[:16])
    struct.pack_into('<Q',initial,8,0x7ff0000000000001)
    first_turn = data[:124+len(turns[0].split('\t')[0])//2]
    source = base + (HERE/'division.lsrk').read_text() + test('division', data)
    source += corrupted('division',first_turn,[(76,2),(84,3),(92,4),(100,5),(108,4),(116,5)])
    source += corrupted('division',initial,[(8,1)])
    pending = struct.pack('<5I2QBQ2IQ',8,0,0,0,10,1,0,1,0xffffffffffffffff,0,0,0x7fefffffffffffff)
    offsets = [0,4,8,12,16,20,28,36,37,45,49,53]
    source += test('pending',pending)+corrupted('pending',pending,[(at,i+1) for i,at in enumerate(offsets)])
    # Adapter misuse, separate from the original actions. Invalid derive
    # identifiers refuse before staging. A store outside the arena refuses
    # before checking declarations. A refused store publishes no write pc.
    for label,index,slot,status,reply,pc in [
        ('last_derive',0xffffffff,1,14,0xffffffff,9),
        ('oversize_derive',0x100000000,1,8,0,0xffffffffffffffff),
        ('undeclared',0,0,13,9,0xffffffffffffffff),
        ('missing_slot',0,2,8,0,0xffffffffffffffff),
    ]:
        row = bytearray(first_turn)
        assert row[133:138]==bytes([34,1,0,0,0])
        struct.pack_into('<I',row,134,slot)
        struct.pack_into('<Q',row,60,index)
        struct.pack_into('<QQ',row,76,status,reply)
        struct.pack_into('<Q',row,116,pc)
        source += test('division',row).replace('test_cp_region_cases_division(',
                                               f'test_cp_region_cases_division_{label}(')
    return source


def nan(tsv, plan=HERE.parents[1]):
    words = [int(x,16) for x in tsv.split()]
    assert len(words)==512
    source = (plan/'vendor/engine/core-eval/numbers.lsrk').read_text()
    base = select(source,['ce_held_bits'])
    return base + (HERE/'nan.lsrk').read_text() + test('nan',struct.pack('<512Q',*words)) + corrupted(
        'nan',struct.pack('<32Q',*words[:32]),[(8,3)])


def lower_edges():
    # Exercise each refusal with the error detail, including precedence
    # of a later wire error over validation of an earlier jump.
    jump = lambda offset: bytes([29])+struct.pack('<I',offset)
    send = lambda a,b: bytes([41])+struct.pack('<IIH',a,b,65535)
    maximum = (1<<24)-1
    space = 0xfffffffd
    cases = [(b'',0,0,0), (bytes([40]),2,0,1), (bytes([40]),1,space,0),
             (bytes([40,40]),2,space,1), (bytes([40,255]),2,1,1),
             (bytes([255]),0,1,0), (bytes([33]),2,1,0),
             (bytes([33,62]),2,0,1), (bytes([33,63]),2,2,0),
             (bytes([33,25]),2,3,25), (bytes([33,255]),1,space,0),
             (send(maximum,maximum),2,0,1), (send(maximum+1,0),2,4,0),
             (send(0,maximum+1),2,4,0), (send(0,maximum+1)[:-1],2,1,0),
             (jump(0),2,5,0), (jump(1),2,6,1), (jump(5),2,0,1),
             (jump(6),2,6,6), (jump(0xffffffff),2,6,0xffffffff),
             (jump(0)+bytes([255]),4,1,5), (jump(0)+bytes([33,255]),4,2,5)]
    # Same jump, first onto the next instruction and then into its operand.
    for target,status,detail in [(6,0,4),(2,6,2)]:
        cases.append((bytes([4,31,target,0,0,0,29,11,0,0,0,40]),8,status,detail))
    lines = ['pub fn test_cp_region_cases_lower_limits() -> u32:',
             '\tfacets no_gc, fuel','\tvar lowered: FixedArray[u64,8]=fixed_new()']
    for i,(raw,size,status,detail) in enumerate(cases,1):
        data = ''.join(f'\\x{x:02x}' for x in raw)
        expected = (status<<32)|detail
        lines.append(f'\tif ce_lower(s: b"{data}", edit steps: lowered.as_mut_slice().take_mut({size}))!={expected}: return {i}')
    return '\n'.join(lines+['\treturn 0',''])


def steps(tsv):
    base = select(implementation(), ['ce_lower'])
    code = base + (HERE/'steps.lsrk').read_text() + lower_edges()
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
    # The corpus tops out at 67 instructions. Exercise the entire pair
    # buffer independently and check its contents against Rust in wire.rs.
    full = struct.pack('<II',256,256)+bytes([4])*256
    full += b''.join(struct.pack('<IQ',pc,0) for pc in range(256))
    code += test('steps',full).replace('test_cp_region_cases_steps(', 'test_cp_region_cases_steps_full(')
    return code, total
