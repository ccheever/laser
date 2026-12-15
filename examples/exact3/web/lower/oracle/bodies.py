import json
from pathlib import Path


def render(kind,args,writer,array,case,literal,flag):
    if kind=='facts':
        from re import findall
        offsets,ops,expected=map(json.loads,findall(r'\[[^\]]*\]',' '.join(args)))
        # The two unguarded root derives load a literal and a scalar slot.
        flags=[0,0]
        setup=array('offsets',offsets)+array('ops',ops)
        setup.append(f'var dst: FixedArray[u8,{len(flags)}]=fixed_new()')
        setup.append(f'let n=web_lower_derive_facts(offsets: offsets.as_slice(), ops: ops.as_slice(), flags: {literal(bytes(flags))}, edit dst: dst.as_mut_slice())')
        setup.append(f'return n=={len(flags)} and dst.as_slice().eq_at(0,{literal(bytes(expected))})')
        case(kind,setup)
        return
    if kind!='body': raise ValueError(kind)
    checked,ranges,words,result,*values=args
    root,middle,end=map(int,ranges.split(','))
    code=b''.join(int(x).to_bytes(8,'little') for x in words.split(','))
    assert len(code)==end*32
    errors={'expression stack underflow':-6,'Some lowering (nested option)':-7,
            'unbound action parameter':-8,'unbound local':-9,
            'StoreSlot lowering (write inside a conditional arm)':-12,
            'conditional arms need equal stack and local shapes':-14,
            'one expression result required':-15,'List lowering':-114,
            'Pop lowering':-136,'Call lowering (Range)':-257}
    status=0
    if result=='err':
        status=errors[bytes.fromhex(values[0]).decode()]
        tag=flags=writes=checks=stages=0
        expected=b''
    else:
        tag,arith,finite,writes,checks,stages,js=values
        flags=int(arith)+int(finite)*2
        expected=bytes.fromhex(js)
    case(kind,[f'return web_lower_case(words: {literal(code)}, expected: {literal(expected)}, root: {root}, middle: {middle}, checked: {flag(checked)}, status: {status}, tag: {tag}, flags: {flags}, writes: {writes}, checks: {checks}, stages: {stages})'])
