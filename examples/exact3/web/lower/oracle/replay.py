from pathlib import Path
import json


def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<=126 and b not in (34,92) else f'\\x{b:02x}' for b in data)+'"'


def flag(n):
    return ('false','true')[int(n)]


def replay_vectors():
    cases=[]
    artifacts=[]
    def case(label,body):
        target=artifacts if label.startswith('artifact_') else cases
        target.append(f'pub fn test_web_lower_{label}_{len(target)}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(body))
    def array(name,words):
        return [f'var {name}: FixedArray[u32,{max(1,len(words))}]=fixed_new()']+[f'{name}[{i}]={n}' for i,n in enumerate(words) if int(n)]
    def writer(label,fn,data,setup=()):
        n=len(data)
        body=list(setup)+[f'var buf: FixedArray[u8,{max(1,n)}]=fixed_new()']
        if n:
            body.append(f'if {fn}edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false')
        body.append(f'if {fn}edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false')
        body.append(f'return buf.as_slice().eq_at(0,{literal(data)})')
        case(label,body)
    for row in Path('oracle/vectors.txt').read_text().splitlines():
        kind,*args=row.split(' ')
        if kind=='source':
            h,data=args
            writer(kind,f'web_lower_helper_source(helper: {h}, ',bytes.fromhex(data))
        elif kind=='call':
            f,tag,refuses,h=args
            case('map',[f'return web_function_helper({f})=={h} and web_call_check({f})=={tag} and web_call_can_refuse({f})=={flag(refuses)}'])
        elif kind=='defs':
            mask,opt,data=args
            opt=int(opt)
            writer(kind,f'web_lower_definitions(mask: {mask}, development: {flag(opt&1)}, equality: {flag(opt>>1)}, ',bytes.fromhex(data))
        elif kind=='concat':
            a,b,x,y=map(bytes.fromhex,args)
            for fn,expected in [('concat_fits',x),('checked_concat',y)]:
                writer(fn,f'web_{fn}(a: {literal(a)}, b: {literal(b)}, ',expected)
        elif kind=='file':
            n,raw,digest=args
            data=bytes.fromhex(raw)
            start=0
            fields=[]
            blob=b''
            while start<len(data):
                length=int.from_bytes(data[start:start+8],'little')
                fields.extend([len(blob),length])
                blob+=data[start+8:start+8+length]
                start+=8+length
            setup=array('spans',fields)
            for fn,expected in [('bytes',data),('digest',digest.encode())]:
                writer(fn,f'web_canonical_artifact_{fn}(store: {literal(blob)}, spans: spans.as_slice().take({len(fields)}), ',expected,setup)
            flat=b''.join(n.to_bytes(4,'little')+blob[a:a+n] for a,n in zip(fields[::2],fields[1::2]))
            setup=[f'var bufstore: FixedArray[u8,{max(1,len(blob))}]=fixed_new()',f'var spans: FixedArray[u32,{max(1,len(fields))}]=fixed_new()']
            for mode,expected in [('false',data),('true',digest.encode())]:
                writer('artifact_'+mode,f'web_lower_artifact(flat: {literal(flat)}, digest: {mode}, edit store: bufstore.as_mut_slice(), edit spans: spans.as_mut_slice(), ',expected,setup)
            writer('sha',f'web_lower_sha256(data: {literal(data)}, ',digest.encode())
        elif kind=='reuse':
            ident,expected,raw=args
            words=raw.split(',') if raw else []
            case(kind,array('ops',words)+[f'return web_lower_reused(ops: ops.as_slice().take({len(words)}), id: {ident})=={flag(expected)}'])
        elif kind=='lift':
            w,same,count,js=args
            w=int(w)
            nodes=[0]*8
            roots=[]
            for i in range(w):
                roots.append(i+2)
                nodes.extend([1 if int(same) else i+1,0,0,1])
            body=array('nodes',nodes)+array('roots',roots)
            body.append(f'var tape: FixedArray[u32,{max(1,w*64)}]=fixed_new()')
            body.append(f'let n=web_lower_lift(nodes: nodes.as_slice(), roots: roots.as_slice().take({w}), edit tape: tape.as_mut_slice())')
            body.append(f'if n!={int(count) or 65}: return false')
            expected=bytes(int(c=='n') for c in js if c!=',')
            if expected:
                body.append(f'let answer: Slice[u8]={literal(expected)}')
                body.extend(['for j in 0..<answer.len:', '\tif tape[j]!=as_u32(answer[j]): return false'])
            body.append('return true')
            case(kind,body)
        else:
            from bodies import render
            render(kind,args,writer,array,case,literal,flag)
    for line in Path('oracle/finite.jsonl').read_text().splitlines():
        words,root,dim,text,expected=json.loads(line)
        fn=f'web_lower_finite_lower(rows: rows.as_slice(), root: {root}, dimension: {flag(dim)}, text: {literal(text.encode())}, '
        writer('visit_fixture',fn,expected.encode(),array('rows',words))
    from extra import extra_cases
    extra_cases(writer,case,literal,flag,array)
    return '\n'.join(cases+artifacts)
