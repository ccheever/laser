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
        else: raise ValueError(kind)
