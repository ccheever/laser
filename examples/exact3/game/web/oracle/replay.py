"""Generate three-arm assertions from raw reference observations."""
import json, re, struct
from pathlib import Path

def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'

def le(b):
    return int.from_bytes(b,'little')

def flag(b):
    return str(bool(b)).lower()

def replay(trace,wire,replay_json):
    tests=[]
    seen=set()
    def test(topic,body):
        if body in seen: return
        seen.add(body)
        lines='\n\t'.join(body)
        tests.append(f'pub fn test_{topic}_{len(tests)}() -> bool:\n\tfacets fuel\n\t{lines}\n')
    def equal(topic,expr,answer):
        test(topic,(f'return {expr}=={answer}',))
    def written(topic,expr,expected,*before,capacity=1024):
        test(topic,(f'var buf: FixedArray[u8, {capacity}]=fixed_new()',*before,
                    f'let n={expr}',f'return n=={len(expected)} and buf.as_slice().eq_at(0,{literal(expected)})'))
    dst='edit dst: buf.as_mut_slice()'
    for line in trace.splitlines():
        key,*a=line.split(' ')
        if key=='trace':
            equal('status',f'gw_status(failed: {flag(int(a[1]))}, poisoned: {a[4]})',a[1])
            equal('next',f'gw_next(ok: {flag(int(a[2])!=2**64-1)}, tick: {int(a[2]) if int(a[2])!=2**64-1 else 0})',a[2])
        if key=='control':
            equal('control',f'gw_control(kind: {a[0]}, index: {a[1]}, bits: 1065353216)',flag(a[2]=='0'))
        if key=='name':
            reason=' '.join(a[2:])
            code=0 if reason=='None' else 1 if 'byte order' in reason else 4 if 'reserved' in reason else 3
            equal('name',f'gw_name(table: {a[0]}, name: {literal(bytes.fromhex(a[1]))}, seen: false)',code)
        if key=='binding':
            text=bytes.fromhex(a[0])
            start=0
            for row in text.split(b'\n'):
                try: words=row.decode().split()
                except UnicodeError: words=None
                op=7 if words is None else 6 if words[1:]==['PointerMotion'] else len(words) if len(words) in [0,2,5] else 8
                test('binding',('var spans: FixedArray[u32, 11]=fixed_new()',
                       f'let op=gw_binding(src: {literal(text)}, start: {start}, edit spans: spans.as_mut_slice())',
                       f'return op=={op}'+(f' and spans[10]=={min(len(text),start+len(row)+1)}' if op<7 else '')))
                start+=len(row)+1
        if key=='state':
            written('state',f'gw_state({dst}, tick: {a[0]}, hash: {a[1]}, cap: 4, game: b"{{}}")',bytes.fromhex(a[2]))
        if key=='size':
            b=bytes.fromhex(a[0])
            written(key,f'gw_size({dst}, w: {le(b[:4])}, h: {le(b[4:])})',b)
        if key=='word':
            b=bytes.fromhex(a[0])
            written(key,f'gw_word({dst}, pos: 0, width: 8, bits: {le(b)})',b)
        if key=='turn':
            b=bytes.fromhex(a[0])
            written(key,f'gw_turn({dst}, draw: {flag(b[0]&1)}, rest: {flag(b[0]&2)}, phase: {le(b[1:5])}, ticks: {le(b[5:])})',b)
        if key=='adopt':
            b=bytes([int(a[1])])*int(a[0])
            code=1 if len(b)<12 else 3
            test(key,('var parts: FixedArray[u64, 3]=fixed_new()',
                      f'return gw_adopt(src: {literal(b)}, narrow: false, edit parts: parts.as_mut_slice())=={code}'))
            written('diagnostic',f'gw_diagnostic(code: {code}, {dst})',bytes.fromhex(a[3]))
        if key in ['adopted','probe']:
            b=bytes.fromhex(a[0])
            obj=json.loads(b)
            h=int(obj['hash'],16)
            if key=='probe':
                written(key,f'gw_probe({dst}, paused: {flag(obj["paused"])}, ticks: {obj["ticks_run"]}, hash: {h})',b)
            else:
                written(key,f'gw_adopted({dst}, outcome: {literal(obj["outcome"].encode())}, tick: {obj["tick"]}, hash: {h}, refused: false, reason: b"")',b)
        if key=='limit':
            result=int(a[1])<<32 | (2 if a[2]=='4' else 0)
            equal(key,f'gw_packet(kind: 0, name: 6, size: {a[0]}, previous: 0, held: 0, used: 4)',result)
        if key=='aggregate':
            i,held,wait,kind=map(int,a)
            previous=held-(4100 if kind==0 else 0)
            equal(key,f'gw_packet(kind: 0, name: {len("row"+a[0])}, size: 4100, previous: 0, held: {previous}, used: 4)',(held<<32)|int(kind==4))
        if key=='row':
            used,kind,name,size=map(int,a[:4])
            equal('credit',f'gw_packet(kind: {kind}, name: {name}, size: {size}, previous: 0, held: 0, used: {used})',(size if kind==0 else 0)<<32)
        if key=='wire':
            b=bytes.fromhex(a[1])
            written(key,f'gw_row({dst}, used: 4, count: 0, kind: {b[4]}, name: b"packet", data: {literal(b[19:])})',b)
            if b[4]==4:
                written('reject',f'gw_reject({dst}, flags: 2, name: 6, size: {a[0]}, previous: 0, held: 0)',b[19:])
        if key=='receipt':
            first=bytes.fromhex(a[0])*int(a[1])
            second=bytes.fromhex(a[2])
            b=bytes.fromhex(a[3])
            test(key,('var buf: FixedArray[u8, 1024]=fixed_new()',
                      f'let a=gw_receipt({dst}, state: 0, mode: 0, chunk: {literal(first)})',
                      f'let b=gw_receipt({dst}, state: a, mode: 0, chunk: {literal(second)})',
                      f'return b=={len(b)+65536*(len(first+second)>1024)} and buf.as_slice().eq_at(0,{literal(b)})'))
        if key=='typed':
            b=bytes.fromhex(a[1])
            test(key,('var buf: FixedArray[u8, 1024]=fixed_new()',
                      f'var n=gw_receipt({dst}, state: 0, mode: 1, chunk: {literal(bytes.fromhex(a[0]))})',
                      f'if n==GW_BAD: n=gw_receipt({dst}, state: 0, mode: 2, chunk: b"")',
                      f'return n=={len(b)} and buf.as_slice().eq_at(0,{literal(b)})'))
        if key in ['page','tables']:
            slots=['actions','publications','messagesIn','messagesOut','bridgeWire','developmentCommands','input','argumentsShape','tickRate','seed','names']
            for row in bytes.fromhex(a[0]).splitlines(keepends=True):
                field,value=row.split(b' = ',1)
                slot=slots.index(field.split()[-1].decode())
                value=value.rstrip(b';\n')
                if slot in [1,2,3,10]:value=value[1:-1]
                number=0
                if slot in [8,9]:
                    number=int(value.rstrip(b'n'))
                    value=b''
                written('export',f'gw_export({dst}, slot: {slot}, value: {literal(value)}, number: {number})',row,capacity=len(row)+1)
    # Mirror the test's canonical typed fields. Pair each input with the
    # bytes in the fixture checked by the unmodified Rust fixture test.
    fields=[[(1,1)],[(255,1)],[(65535,2)],[(123456,4)],[(99,8)],[(-128,1)],[(-32768,2)],[(-123456,4)],[(-99,8)],
            [(le(struct.pack('<f',1.25)),4)],[(le(struct.pack('<d',1.5)),8)],[(6,4),'世界'.encode()],
            [(7,4),(5,4),b'score'],[(2,4),(8,4)],[(1,1),(9,4)],[(1,4),(2,4)],[(3,4),(3,4),(4,4),(5,4)],[(0,1)]]
    for row,data in zip(fields,wire,strict=True):
        calls=['var p: u32=0']
        for field in row:
            if isinstance(field,bytes):calls.append(f'p=gd_copy({dst}, at: p, src: {literal(field)})')
            else:
                num,width=field
                calls.append(f'p=gw_word({dst}, pos: p, width: {width}, bits: {num%(1<<64)})')
        written('canonical','p',bytes(data),*calls)
    sprite=json.loads(replay_json)
    word=sprite['x']|(sprite['cell']<<8)|(sprite['score']<<16)
    equal('walk','gw_walk(sprite: 0, left: false, right: true)',word)
    written('replay',f'gw_replay({dst}, sprite: {word}, hash: {int(sprite["hash"],16)})',replay_json.strip().encode())
    for row in trace.splitlines():
        if row.startswith('name ') and ' Some(' in row:
            result=json.loads(row.split(' Some(',1)[1][:-1])
            table,what=result.split(': ',1)
            label=what[what.index('"'):what.rindex('"')+1]
            code=1 if 'byte order' in result else 4 if 'reserved' in result else 3
            written('reason',f'gw_reason({dst}, code: {code}, table: {literal(table.encode())}, label: {literal(label.encode())}, size: 0)',result.encode())
        if row.startswith(('entry Err(', 'clash Err(')):
            result=json.loads(row.split('Err(',1)[1][:-1])
            name,key=re.search(r'named `(.*)` have one id, (0x[0-9a-f]+)',result).groups()
            written('clash',f'gw_clash({dst}, code: 2, held: {literal(name.encode())}, name: {literal(name.encode())}, key: {literal(key.encode())})',result.encode())
    return '\n'.join(tests)
