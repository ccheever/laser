import json, re, struct
from pathlib import Path

def literal(value):
    data=value.encode() if isinstance(value,str) else bytes(value)
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in data)+'"'

def packed(values):
    return literal(struct.pack('<%dI'%len(values),*values))

def signature(k,kind):
    args=re.search(r'pub fn '+kind+r'\(([^)]+)\)',k)[1]
    labels=[]
    pending=[]
    for arg in args.split(', '):
        pending.append(arg.split(':')[0])
        if ':' in arg:
            labels.extend((name,arg.split(': ')[1]) for name in pending)
            pending=[]
    return labels

def wire(args,expected):
    flags,fail=args
    published,failed=expected
    seq=prev=0
    lines=['var job: FixedArray[u32, 6]=fixed_new()']
    for handle in published+([fail] if failed else []):
        lines.append(f'if at_motion_wire_step(flags: {flags}, generation: 9, sequence: {seq}, reply: {prev}, failed: false, edit job: job.as_mut_slice())!={handle} or job[3]!={prev}: return false')
        seq+=1
        prev=handle
        lines.append(f'if job[1]!={seq} or job[2]!={handle}: return false')
    lines.append(f'return at_motion_wire_step(flags: {flags}, generation: 9, sequence: {seq}, reply: {prev}, failed: {str(failed).lower()}, edit job: job.as_mut_slice())=={4 if failed else 0} and job[3]=={0 if failed else prev} and job[2]==0')
    return lines

def body(k,kind,args,expected):
    if kind=='wire': return wire(args,expected)
    sig=signature(k,kind)
    assert len(sig)==len(args)+1+(kind=='at_owner_policy')
    lines=[]
    actual=[]
    for (key,t),value in zip(sig,args):
        if t=='Slice[u32]':
            lines.append(f'var a_{key}: FixedArray[u32, {max(len(value),1)}]=fixed_new()')
            if value:
                lines.append(f'let _=window_load(s: {packed(value)}, edit dst: a_{key}.as_mut_slice())')
            val=f'a_{key}.as_slice().take({len(value)})'
        elif t=='Slice[u8]': val=literal(value)
        else: val=str(value).lower()
        actual.append(key+': '+val)
    if kind=='at_owner_policy':
        lines.append(f'var scratch: FixedArray[u32, {len(args[2])}]=fixed_new()')
        actual.append('edit scratch: scratch.as_mut_slice()')
    n=len(expected.encode()) if isinstance(expected,str) else len(expected)
    words=sig[-1][1]=='Slice[u32]'
    ty='u32' if words else 'u8'
    lines.append(f'var buf: FixedArray[{ty}, {max(1,n)}]=fixed_new()')
    def call(size):
        return kind+'('+', '.join(actual+[f'edit dst: buf.as_mut_slice().take_mut({size})'])+')'
    if kind=='at_owner_policy' and args[0] and not args[1] and expected[2] and b'search' in bytes(args[-1]):
        # The provider needs scratch for this input. Also try an out-of-range parent.
        short=call(n).replace('scratch.as_mut_slice()', 'scratch.as_mut_slice().take_mut(0)')
        slot=args[2][1]+10*next(i for i,t in enumerate(args[3][::33]) if t==5)
        lines.extend([f'if {short} != -15 or buf[0]!=0: return false', f'a_sites[{slot}]={args[2][0]}',
                      f'if {call(n)}!=AT_WINDOWS_INVALID or buf[0]!=0: return false',
                      f'a_sites[{slot}]={args[2][slot]}'])
    if n:
        lines.extend([f'if {call(n-1)} != -{n}: return false','if buf[0]!=0: return false'])
    lines.append(f'if {call(n)}!={n}: return false')
    if words: lines.append(f'return window_equal(s: {packed(expected)}, dst: buf.as_slice().take({n}))')
    else: lines.append(f'return buf.as_slice().eq_at(0,{literal(expected)})')
    return lines

def replay(k,rows):
    tests=[Path('oracle/private.lsrk').read_text()]
    for i,(kind,args,expected) in enumerate(rows):
        lines=body(k,kind,args,expected)
        tests.append(f'@export_abi\npub fn test_at_{kind}_{i}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(lines))
    return '\n'.join(tests)+'\n'
