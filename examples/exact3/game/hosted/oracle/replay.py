def replay(rows):
    lines=['pub fn test_hw_ring() -> bool:', '\tfacets fuel','\tvar log: FixedArray[u64, 3]=fixed_new()']
    for row in rows.splitlines():
        kind,n,size,total,lost=row.split()
        if n=='0': lines.append('\tif hw_timing(edit log: log.as_mut_slice(), clear: true)!=2: return false')
        else:
            lines.extend([f'\tfor i in 0..<{n}:','\t\tlet before=log[2]','\t\tlet evict=hw_timing(edit log: log.as_mut_slice(), clear: false)','\t\tif as_u64(evict)!=log[2]-before: return false'])
        lines.append(f'\tif log[0]!={size} or log[1]!={total} or log[2]!={lost}: return false')
    return '\n'.join(lines+['\treturn true',''])


def literal(hexstr):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(hexstr))+'"'

def probes(rows):
    out=[]
    for j,row in enumerate(rows.splitlines()):
        op,*args=row.split(' ')
        def add(s):out.append('\t'+s)
        out.append(f'pub fn test_hw_{op}_{j}() -> bool:')
        if op in ('plain','json'):
            add('var dst: FixedArray[u8, 512]=fixed_new()')
            add('var stack: FixedArray[u32, 12]=fixed_new()')
            if op=='plain':
                tag,b,expected=args
                add('var schema: FixedArray[u32, 6]=fixed_new()')
                add(f'schema[0]={tag}')
                add('schema[1]=6')
                add(f'let n=hw_plain(schema: schema.as_slice(), names: b"", data: {literal(b)}, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())')
            else:
                b,expected=args
                add('var rows: FixedArray[u32, 24]=fixed_new()')
                add('var state: FixedArray[u64, 4]=fixed_new()')
                add('var key: FixedArray[u8, 128]=fixed_new()')
                add('var scratch: FixedArray[u8, 128]=fixed_new()')
                add('if hw_declare(edit rows: rows.as_mut_slice(), used: 0, keys: b"b", start: 0, id: 0, formed: true)!=12: return false')
                add('if hw_declare(edit rows: rows.as_mut_slice(), used: 12, keys: b"ba", start: 1, id: 1, formed: true)!=24: return false')
                add('if hw_index(edit rows: rows.as_mut_slice(), keys: b"ba")!=24: return false')
                add(f'let ok=hw_snapshot(edit state: state.as_mut_slice(), edit rows: rows.as_mut_slice(), keys: b"ba", src: {literal(b)}, edit stack: scratch.as_mut_slice(), edit key: key.as_mut_slice())')
                if expected=='bad':
                    add('return not ok')
                    continue
                add('if not ok: return false')
                add(f'let n=hw_object(rows: rows.as_slice(), keys: b"ba", data: {literal(b)}, edit dst: dst.as_mut_slice())')
            if expected=='bad':add('return n==4294967295')
            else:
                add('let got=dst.as_slice()')
                add(f'return n=={len(expected)//2} and got.eq_at(0, {literal(expected)})')
            continue
        if op=='motion':
            x,y,ok=args
            add(f'return (hw_admit(kind: 4, view: 0, bits: 1, x: f64_from_bits({x}), y: f64_from_bits({y}), ox: 0.0, oy: 0.0, ratio: 0.0, used: 0, length: 0)==0)=={ok}')
            continue
        if op=='hex':
            h,r=args
            add('var pin: FixedArray[u8, 32]=fixed_new()')
            add(f'return hw_unhex(text: {literal(h)}, edit pin: pin.as_mut_slice())=={r}')
            continue
        add('facets fuel')
        add('var w: FixedArray[u64, 38]=fixed_new()')
        add('if hw_init(edit w: w.as_mut_slice(), hz: 60, devices: true)!=0: return false')
        if op=='pressure':
            m,t,s,rate,x,y=args
            add('var facts: FixedArray[f32, 7]=fixed_new()')
            add('var px: FixedArray[u32, 5]=fixed_new()')
            add('facts[0]=400.0')
            add('facts[1]=200.0')
            add('facts[2]=2.0')
            add('w[16]=1')
            add(f'if hw_pressure(edit w: w.as_mut_slice(), memory: {m}, thermal: {t}): return false')
            add('if hw_view(w: w.as_slice(), facts: facts.as_slice(), old: facts.as_slice(), edit pixels: px.as_mut_slice(), internal: false)!=1: return false')
            add(f'return px[0]==800 and px[1]==400 and px[3]=={x} and px[4]=={y} and w[2]=={s} and w[1]=={rate}')
        elif op=='custom':
            n,ok=args
            add(f'return (hw_custom(edit w: w.as_mut_slice(), present: true, length: {n})==1)=={ok}')
        elif op=='haptic':
            n,length,total=args
            add('var fifo: FixedArray[u32, 96]=fixed_new()')
            add(f'for i in 0..<{n}:')
            add('\tlet _=hw_push(edit w: w.as_mut_slice(), edit fifo: fifo.as_mut_slice(), kind: i, intensity: 1048576000, sharpness: 1061158912)')
            add('let n=hw_drain(edit w: w.as_mut_slice(), flush: false)')
            add('var sum_kind: u32=0')
            add('for i in 0..<n:')
            add('\tsum_kind+=fifo[3*i]')
            add('\tif fifo[3*i+1]!=1048576000 or fifo[3*i+2]!=1061158912: return false')
            add(f'return n=={length} and sum_kind=={total} and w[33]==0')
        elif op=='save':
            mark,now,initial,restored=args
            add('var buf: FixedArray[u8, 43]=fixed_new()')
            add('var span: FixedArray[u64, 2]=fixed_new()')
            for k,(stamp,header) in enumerate([(mark,initial),(now,restored)]):
                add(f'if hw_assemble_test(w: w.as_slice(), at: {stamp}, sim: b"", settings: b"", queue: b"", record: b"", edit dst: buf.as_mut_slice())!=43: return false')
                add(f'if not gh_eq(a: buf.as_slice(), b: {literal(header+"00"*16)}): return false')
                if not k:
                    add('for i in 0..<5:')
                    add(f'\tif hw_read_test(edit w: w.as_mut_slice(), bytes: buf.as_slice(), now: {now}, edit span: span.as_mut_slice(), step: i, reading: false)!=i+1: return false')
                    add('\tif i<4 and (span[0]!=as_u64(31+4*i) or span[1]!=as_u64(31+4*i)): return false')
            add('return true')
        else:raise ValueError(row)
    return '\n'.join(out)+'\n'
