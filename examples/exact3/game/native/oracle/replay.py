from pathlib import Path
import sys

def literal(h):
    if h=="-": h=""
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'

def replay(line):
    op,*row=line.split()
    if op in ('metrics','invalid'):
        w,h=row[:2]
        data=literal(row[2] if op=='metrics' else '010203')
        call=f'gn_metrics(rgba: {data}, width: {w}, height: {h}, edit bits: a.as_mut_slice())'
        yield 'var a: FixedArray[u32, 8]=fixed_new()'
        if op=='invalid':
            yield 'a[0]=123'
            yield f'return {call}==1 and a[0]==123'
        else:
            yield f'if {call}!=0: return false'
            yield 'return '+' and '.join(f'a[{i}]=={x}' for i,x in enumerate(row[3:]))
    elif op in ('png','envelope'):
        size=len(row[-1])//2
        yield f'var dst: FixedArray[u8, {size}]=fixed_new()'
        if op=='png':
            w,h,flip,pix,_=row
            fn=f'gn_held_png(pixels: {literal(pix)}, width: {w}, height: {h}, flipped: {flip}, '
        else:
            fn=f'gn_envelope(save: {literal(row[0])}, prefs: {literal(row[1])}, '
        yield f'if {fn}edit dst: dst.as_mut_slice().take_mut({size-1}))!={size}: return false'
        yield 'if dst[0]!=0: return false'
        yield f'if {fn}edit dst: dst.as_mut_slice())!={size}: return false'
        yield f'return dst.as_slice().eq_at(0, {literal(row[-1])})'
    elif op=='parts':
        yield 'var a: FixedArray[u32, 3]=fixed_new()'
        yield f'if gn_parts(bytes: {literal(row[0])}, edit ends: a.as_mut_slice())!={row[1]}: return false'
        ends=row[2:] or [0,0,0]
        yield 'return '+' and '.join(f'a[{i}]=={x}' for i,x in enumerate(ends))
    elif op=='period':
        yield f'return gn_side_period({row[0]})=={row[1]}'
    elif op=='restart':
        yield f'return gn_metal_restart(have: {row[0]}, elapsed_seconds: {row[1]})=={row[2]}'
    elif op=='nanos':
        yield f'return gn_world_nanos(sec: {row[0]}, sub: {row[1]})=={row[2]}'
    elif op=='deadline':
        yield 'var a: FixedArray[u64, 2]=fixed_new()'
        args=', '.join(f'{k}: {x}' for k,x in zip('have ls ln ns nn ps pn'.split(),row))
        yield f'if not gn_world_deadline({args}, edit dst: a.as_mut_slice()): return false'
        yield f'return a[0]=={row[-2]} and a[1]=={row[-1]}'
    elif op=='writer':
        args=', '.join(f'{k}: {x}' for k,x in zip('seed stop full trace recorded status published left'.split(),row))
        yield f'return gn_writer_case({args})'
    elif op=='errno':
        yield f'return gn_os_error({row[0]})=={row[1]}'
    elif op=='command':
        args=[] if row[0]=='-' else row[0].split('|')
        yield 'var slots: FixedArray[u64, 22]=fixed_new()'
        yield 'var targets: FixedArray[u64, 32]=fixed_new()'
        yield 'var rc: u32=0'
        for i,arg in enumerate(args):
            yield f'if rc==0: rc=gn_command_token(token: {literal(arg.encode().hex())}, index: {i}, debug: true, edit s: slots.as_mut_slice(), edit targets: targets.as_mut_slice())'
        yield 'if rc==0: rc=gn_command_finish(edit s: slots.as_mut_slice())'
        yield f'if rc!={row[1]}: return false'
        for i,v in enumerate(row[2:],1):
            if i==19: continue
            expr=f'slots[{i}]' if i<=20 else f'targets[{i-21}]'
            if i==18: expr=f'({expr}&0xe000)'
            yield f'if {expr}!={v}: return false'
        yield 'return true'
    else:
        raise ValueError(op)

def joined(files):
    deps={'command':['vendor/base/fields','vendor/base/number'],'pacing':['types'],'png':['vendor/base/checksum']}
    names=list(dict.fromkeys(d for f in files for d in deps.get(f,[])))+files
    return ''.join(line+'\n' for f in names for line in Path(f+'.lsrk').read_text().splitlines() if not line.startswith('from '))

def program(files):
    source=joined(files)
    for f in files:
        p=Path('oracle',f+'.txt')
        if p.exists():
            for i,line in enumerate(p.read_text().splitlines()):
                source+=f'pub fn test_gn_{f}_{i}() -> bool:\n'
                source+=''.join('\t'+s+'\n' for s in replay(line))
        p=Path('oracle',f+'_test.lsrk')
        if p.exists(): source+=p.read_text()+'\n'
    return source

if __name__=='__main__':
    print(program(sys.argv[1:]))
