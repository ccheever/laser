import json
from assemble import assemble
from pathlib import Path
import struct
import sys

def literal(raw):
    return 'b"' + ''.join('\\x%02x' % b for b in raw) + '"'

def rng():
    raw = Path('oracle/rng.tsv').read_text().splitlines()
    print(Path('oracle/rng_replay.lsrk').read_text())
    for i in range(0, len(raw), 128):
        b = b''.join(struct.pack('<10Q', *map(int, row.split())) for row in raw[i:i+128])
        print(f'pub fn test_dt_rng_{i}() -> u32:\n\treturn dt_rng_vector({literal(b)})')

def line(s):
    print('\t'+s)

def array(name, values, ty='u32'):
    line(f'var {name}: FixedArray[{ty},{max(1,len(values))}]=fixed_new()')
    for i,val in enumerate(values):
        if val:
            line(f'{name}[{i}]={val}')

def state_path():
    v=json.loads(Path('oracle/state_path.json').read_text())
    for i in range(0,len(v['items']),12):
        print(f'pub fn test_dt_items_{i}() -> u32:')
        for j,(s,index,record,span) in enumerate(v['items'][i:i+12]):
            line(f'if dt_state_item(s: {literal(s.encode())}, index: {index}, record_value: {str(record).lower()})!={span}: return {i+j+1}')
        line('return 0')
    print('pub fn test_dt_values() -> u32:')
    for k in ('types','fields','roots','ends'):
        array('v_'+k,v[k])
    line('let names='+literal(v['names']))
    line('let text='+literal(v['text']))
    for i,(path,span) in enumerate(v['paths']):
        line(f'if dt_state_value(types: v_types.as_slice(), fields: v_fields.as_slice(), roots: v_roots.as_slice(), names:, text:, ends: v_ends.as_slice(), path: {literal(path.encode())})!={span}: return {i+1}')
    line('return 0')
    print(Path('oracle/state_edges.lsrk').read_text())
    # A cyclic schema is a private check of the traversal budget.
    print('pub fn test_dt_path_depth() -> u32:')
    array('types',[4,0,0,0,0,0,0])
    array('fields',[0])
    for n in (63,64):
        text = b'some('*n + b'none' + b')'*n
        want = (5*n << 32) + 4 if n==63 else 'DT_MISSING'
        line(f'if dt_path_follow(types: types.as_slice(), fields: fields.as_slice(), names: b"", text: {literal(text)}, path: b"x", root_ty: 0, first: 0, last: {len(text)}, dot: 1)!={want}: return {n}')
    line('return 0')

def census():
    v=json.loads(Path('oracle/census.json').read_text())
    print('pub fn test_dt_reasons() -> u32:')
    for i,(s,cls) in enumerate(v['classes']):
        line(f'if dt_refusal_class({literal(s.encode())})!={cls}: return {i+1}')
    line('return 0')
    for i,case in enumerate(v['observations']):
        print(f'pub fn test_dt_census_{i}() -> u32:')
        text=b''
        ends=[]
        for s in case['lines']:
            text+=s.encode()
            ends.append(len(text))
        array('ends',ends)
        for name,size,ty in [('totals',12,'u64'),('data',len(text),'u8'),('keys',3*len(ends),'u32'),('found',5*len(ends),'u32')]:
            array(name,[0]*size,ty)
        line('let text='+literal(text))
        line(f'let n=dt_census_observe(text:, ends: ends.as_slice().take({len(ends)}), edit totals: totals.as_mut_slice(), edit data: data.as_mut_slice(), edit keys: keys.as_mut_slice(), edit findings: found.as_mut_slice())')
        line(f'if n!={len(case["findings"])}: return 1')
        line(f'if dt_census_passed(totals.as_slice())!={str(case["passed"]).lower()}: return 2')
        for k,w in enumerate(case['totals']):
            line(f'if totals[{k}]!={w}: return {k+3}')
        for k,(name,flags) in enumerate(case['names']):
            line(f'if keys[{3*k+1}]!={len(name.encode())} or keys[{3*k+2}]!={flags}: return 20')
            line(f'if not data.as_slice().eq_at(keys[{3*k}],{literal(name.encode())}): return 21')
        for k,(cls,at,s,reason) in enumerate(case['findings']):
            j=5*k
            line(f'if found[{j}]!={cls} or found[{j+1}]!={at}: return 22')
            # Compare the source line and the exact reason as projected by K.
            line(f'let first{k}=dt_line_start(ends: ends.as_slice(), i: found[{j+2}])')
            line(f'if ends[found[{j+2}]]-first{k}!={len(s.encode())} or not text.eq_at(first{k},{literal(s.encode())}): return 23')
            line(f'if found[{j+4}]!={len(reason.encode())} or not text.eq_at(found[{j+3}],{literal(reason.encode())}): return 24')
        line('return 0')
    print(Path('oracle/census_edges.lsrk').read_text())

def mirror():
    print(Path('oracle/mirror_replay.lsrk').read_text())
    def u(n): return struct.pack('<I',n)
    def blob(b): return u(len(b))+bytes(b)
    for i,trace in enumerate(json.loads(Path('oracle/mirror.json').read_text())):
        v=b''
        for packet,error,rows,ids in trace:
            v+=blob(packet)+blob((error or '').encode())+u(len(rows))
            for slot,generation,text in rows:
                v+=u(slot)+u(generation)+blob(text.encode())
            for value in ids:
                v+=u(0xffffffff) if value is None else blob(value.encode())
        print(f'pub fn test_dt_mirror_{i}() -> u32:')
        line(f'return dt_mirror_trace({literal(v)})')

if __name__ == '__main__':
    unit = sys.argv[1]
    print(assemble(Path(sys.argv[2]) if len(sys.argv)>2 else Path.cwd(), [unit]))
    globals()[unit]()
