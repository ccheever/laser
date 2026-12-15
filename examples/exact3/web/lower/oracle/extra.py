from pathlib import Path

def extra_cases(writer,case,literal,flag,array):
    for line in Path('oracle/vectors.extra').read_text().splitlines():
        kind,*args=line.split(' ')
        if kind=='reasons':
            words,first,extended,expected,wire=args
            nums=words.split(',')
            setup=[f'var ops: FixedArray[u64,{len(nums)}]=fixed_new()']
            setup.extend(f'ops[{i}]={v}' for i,v in enumerate(nums) if int(v))
            setup.append(f'if web_lower_is_extended(ops.as_slice())!={flag(extended)}: return false')
            writer(kind,f'web_lower_refusals(ops: ops.as_slice(), slots: {literal(bytes([0,0,0,1]))}, first: {literal(bytes.fromhex(first))}, ',bytes.fromhex(expected),setup)
        elif kind=='parameter':
            bits,mode,expected,finite,js=args
            n=1 if mode=='0' else 2
            setup=['var code: FixedArray[u64,4]=fixed_new()', 'code[1]=9',
                   'var params: FixedArray[u64,8]=fixed_new()', f'params[3]={bits}',
                   'params[4]=13', f'params[5]={int(mode=="2")}', 'params[6]=1',
                   'var ids: FixedArray[u32,3]=fixed_new()', 'ids[0]=1',
                   'var roots: FixedArray[u32,1]=fixed_new()', f'roots[0]={n}',
                   'var graphbuf: FixedArray[u64,64]=fixed_new()',
                   f'let size=web_lower_bound_parameters(code: code.as_slice(), root: 1, derives: ids.as_slice().take(0), slots: b"", params: params.as_slice().take({n*4}), links: ids.as_slice(), roots: roots.as_slice(), routed: false, edit dst: graphbuf.as_mut_slice())',
                   'if size<8: return false','let root=as_u32(graphbuf[0])*8',
                   f'if (graphbuf[root+7]&2)!={int(finite)*2} or graphbuf[root]!={13 if n==2 else 0}: return false',
                   'let source='+('as_u32(graphbuf[root+2])*8' if n==2 else 'root'),
                   f'if graphbuf[source+5]!={expected}: return false']
            writer(kind,'web_lower_js(graph: graphbuf.as_slice().take(as_u32(size)), text: b"", spans: ids.as_slice().take(0), ',bytes.fromhex(js),setup)
        elif kind=='fold':
            f,arity,s,t,x,y,tag,bits,text=args
            b,c={1:(255,255),2:(1,255),3:(0,0)}[int(arity)]
            data=bytes.fromhex(text.removesuffix("."))
            n=len(data)
            setup=['var result: FixedArray[u64,2]=fixed_new()', f'var buf: FixedArray[u8,{max(n,1)}]=fixed_new()']
            call=f'web_lower_fold(f: {f}, a: 1, b: {b}, c: {c}, s: {literal(bytes.fromhex(s))}, t: {literal(bytes.fromhex(t))}, x: {x}, y: {y}, edit result: result.as_mut_slice(), edit dst: buf.as_mut_slice()'
            if n: setup.append(f'if {call}.take_mut({n-1}))!=-1: return false')
            setup.append(f'if {call}.take_mut({n}))!={n}: return false')
            setup.append(f'return result[0]=={tag} and result[1]=={bits} and buf.as_slice().eq_at(0,{literal(data)})')
            case(kind,setup)
        elif kind=='field':
            pw,auto,value=args
            data=bytes.fromhex(value.removesuffix('.'))
            setup=array('rows',[0,0,0,0,0,1])+array('spans',[0,len(data)])
            for prop,expected in enumerate([pw,auto]):
                setup.append(f'if web_lower_field_matches(rows: rows.as_slice(), root: 0, evidence: 0, prop: {prop}, spans: spans.as_slice(), text: {literal(data)})!={expected}: return false')
            case('field_literal',setup+['return true'])
        elif kind=='publish':
            value,sid,raw,bad,action,digest,h1,js1,h2,js2,unknown=args
            value,raw,bad,action,js1,js2,unknown=map(bytes.fromhex,[value,raw,bad,action,js1,js2,unknown])
            text=b'dbadset'+value+raw+bad+action
            start=7+len(value)
            words=[0,1,start,len(raw),0,1,3,start+len(raw),len(bad),0,4,3,start+len(raw)+len(bad),len(action),1]
            setup=array('rows',words)+array('strings',[0,0]*int(sid)+[7,len(value)])
            for name,ty,n in [('code',64,64),('graph',64,160),('scratch',32,int(sid)+25),('store',8,256),('spans',32,int(sid)*2+10),('pool',8,160),('tmp',8,64),('kept',8,1),('dst',8,320),('index',32,20)]:
                setup.append(f'var {name}: FixedArray[u{ty},{n}]=fixed_new()')
            edits=', '.join(f'edit {k}: {k}.as_mut_slice()' for k in 'code graph scratch store spans pool tmp kept dst index'.split())
            setup.append(f'let n=web_lower_publish(digest: b"{digest}", recipe: b"recipe", text: {literal(text)}, strings: strings.as_slice(), candidates: rows.as_slice(), derives: 2, slots: {literal(bytes([2,0]))}, routed: false, {edits})')
            fields=[digest.encode(),b'recipe',b'derive d',h1.encode(),js1,b'action set',h2.encode(),js2,unknown]
            setup.append(f'if n!={sum(map(len,fields))} or index[4]!=2 or index[5]!=1: return false')
            for off,v in zip([0,2,6,8,10,12,14,16,18],fields):
                setup.append(f'if index[{off+1}]!={len(v)} or not dst.as_slice().eq_at(index[{off}],{literal(v)}): return false')
            case('publish_plan',setup+['return true'])
        elif kind=='hint':
            a,b,data=args
            a,b=(bytes.fromhex(x[:-1]) for x in (a,b))
            vals=[bytes.fromhex(x[:-1]) for x in data.split(',')]
            setup=array('rows',[0,0,0,len(a),0,0,len(a),len(b),1,2,0,0])
            setup+=['var ids: FixedArray[u32,4]=fixed_new()',f'let text: Slice[u8]={literal(a+b)}',
                    f'if web_lower_hint_values(entries: rows.as_slice(), root: 3, text:, edit hints: ids.as_mut_slice())!={len(vals)}: return false']
            for i,v in enumerate(vals):
                setup.append(f'if ids[{i*2+1}]!={len(v)} or not text.eq_at(ids[{i*2}],{literal(v)}): return false')
            case('hint_literal',setup+['return true'])
        elif kind=='validation':
            import hashlib
            i=int(args[0])
            expected=bytes.fromhex(args[1][:-1])
            if i==4:
                fields=[b'derive d',b'h',b'"a\\b"']
                text=b''.join(fields)
                rows=[0,8,8,1,9,5]
                writer('verify_diff',f'web_lower_verify_bodies(text: {literal(text)}, rows: rows.as_slice(), expected: rows.as_slice().take(0), ',expected,array('rows',rows))
            else:
                actual=hashlib.sha256(b'page').hexdigest()
                artifact='X' if i==1 else actual
                recipe='Y' if i==2 else 'r'
                unknown='a\0\nα\u0301'.encode()
                writer('verify_header',f'web_lower_verify_header(artifact: b"{artifact}", actual: b"{actual}", recipe: b"{recipe}", expected: b"r", closed: {flag(i!=0)}, text: {literal(unknown)}, unknown: rows.as_slice(), ',expected,array('rows',[0,1,1,len(unknown)-1]))
        else: raise ValueError(kind)
