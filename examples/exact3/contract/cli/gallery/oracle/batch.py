from replay import words,literal,test
import json


def catalog(rows):
    code='from "catalog.lsrk" import cli_catalog, cli_path_keys\n'
    for i,row in enumerate(rows.splitlines()):
        text,ends,data,dst,varied=map(json.loads,row.split('\t'))
        lines=words('data',data)+words('ends',ends)
        lines+=[f'var dst: FixedArray[u32, {len(dst)}]=fixed_new()',
                f'var varied: FixedArray[u32, {len(varied)}]=fixed_new()']
        call=f'cli_catalog(text: {literal(text)}, ends: ends.as_slice().take({len(ends)}), edit data: data.as_mut_slice().take_mut({len(data)}), edit dst: dst.as_mut_slice()'
        lines+=[f'if {call}.take_mut({len(dst)-1}), edit varied: varied.as_mut_slice())!=-1: return false',
                f'if {call}, edit varied: varied.as_mut_slice().take_mut({len(varied)-1}))!=-1: return false',
                f'if {call}, edit varied: varied.as_mut_slice())!={len(dst)}: return false']
        for name,answers in [('dst',dst),('varied',varied)]:
            lines += [f'if {name}[{j}]!={x}: return false' for j,x in enumerate(answers)]
        code+=test('catalog_'+str(i),lines)
    return code.replace('\tfacets no_gc, fuel\n','')


def options(rows):
    code='from "options.lsrk" import cli_preview_parse\n'
    seen=set()
    for i,line in enumerate(rows.splitlines()):
        if line.startswith('F\t'): continue
        inputs,state=map(json.loads,line.split('\t'))
        key=tuple((a,bool(msg)) for a,_,_,_,msg in inputs)
        if key in seen: continue
        seen.add(key)
        text=b''
        attrs=[]
        issues=[]
        msg=b''
        lines=[f'var bits: FixedArray[u64, {max(1,len(inputs))}]=fixed_new()']
        for j,(name,kind,bits,value,message) in enumerate(inputs):
            text+=name.encode()
            mid=len(text)
            text+=value.encode()
            attrs.extend([mid,len(text),kind])
            lines.append(f'bits[{j}]={bits}')
            if message:
                msg+=message.encode()
                issues.extend([j,int(message.startswith('unknown')),len(msg)])
        lines+=words('attrs',attrs)
        lines+=['var state: FixedArray[u64, 6]=fixed_new()','var scratch: FixedArray[u8, 256]=fixed_new()',
                f'var issues: FixedArray[u32, {max(1,len(issues))}]=fixed_new()',
                f'var dst: FixedArray[u8, {max(1,len(msg))}]=fixed_new()']
        call=f'cli_preview_parse(text: {literal(text)},attrs: attrs.as_slice().take({len(attrs)}),bits: bits.as_slice().take({len(inputs)}),edit state: state.as_mut_slice(),edit issues: issues.as_mut_slice(),edit scratch: scratch.as_mut_slice(),edit messages: dst.as_mut_slice()'
        if msg:
            lines+=[f'if {call}.take_mut({len(msg)-1}))!=-1: return false']
        lines+=[f'if {call})!={len(issues)//3}: return false']
        if msg: lines+=[f'if not dst.as_slice().eq_at(0,{literal(msg)}): return false']
        for name,values in [('state',state),('issues',issues)]:
            lines+=[f'if {name}[{j}]!={v}: return false' for j,v in enumerate(values)]
        code+=test('options_'+str(i),lines)
    return code.replace('\tfacets no_gc, fuel\n','')


def bindings(graph,actions):
    code='from "bindings.lsrk" import cli_inert_collect, cli_inert_publish\n'
    trees={}
    for line in graph.splitlines():
        c,p,t,o,s,r=line.split('\t')
        trees.setdefault((t,o,s),[]).append((int(c),int(p),json.loads(r)[3]))
    for i,(key,rows) in enumerate(trees.items()):
        if i and not any(r[2] for r in rows): continue
        tree,offsets,text=map(json.loads,key)
        query=[]
        packed=[]
        starts=[0]
        for c,p,sig in rows:
            query.extend([c,p])
            packed+=sig
            starts.append(len(packed))
        lines=words('tree',tree)+words('offsets',offsets)+words('q',query)
        lines+=[f'var starts: FixedArray[u32, {len(starts)}]=fixed_new()',
                f'var pairs: FixedArray[u32, {max(1,len(packed))}]=fixed_new()']
        call=f'cli_inert_collect(tree: tree.as_slice(), offsets: offsets.as_slice(), text: {literal(text)}, queries: q.as_slice(), edit pairs: pairs.as_mut_slice(), edit starts: starts.as_mut_slice())'
        lines+=[f'if {call}!={len(packed)}: return false']
        for name,values in [('starts',starts),('pairs',packed)]:
            lines+=[f'if {name}[{j}]!={v}: return false' for j,v in enumerate(values)]
        for buf,n in [('starts',len(starts)),('pairs',len(packed))]:
            if n:
                short=call.replace(buf+'.as_mut_slice()',buf+f'.as_mut_slice().take_mut({n-1})')
                lines+=[f'if {short}!=-1: return false']
        odd=call.replace('q.as_slice()','q.as_slice().take(1)')
        lines+=[f'if {odd}!=-2: return false']
        code+=test('collect_'+str(i),lines)
    for i,row in enumerate(actions.splitlines()):
        if not row.startswith('A\t'): continue
        sigs,labels,decl=map(json.loads,row.split('\t')[1:])
        if not decl and i!=next(j for j,r in enumerate(actions.splitlines()) if r.startswith('A\t')): continue
        starts=[0]
        pairs=[]
        for sig in sigs:
            pairs+=sig
            starts.append(len(pairs))
        ids=[j for j,label in enumerate(labels) if label!='noop' and labels.index(label)==j]
        order=[labels.index(d.split('(')[0].split()[-1]) for d in decl.splitlines()]
        assert sorted(order)==ids
        prefix=b'noop_boolnoop_bool_2'
        text=prefix
        ends=[9,len(prefix)]
        for j in ids:
            text+=labels[j].encode()
            ends.append(len(text))
        dst=decl.encode()
        n=len(ids)
        lines=words('pairs',pairs)+words('starts',starts)
        lines+=[f'var ids: FixedArray[u32, {max(1,n)}]=fixed_new()',
                f'var order: FixedArray[u32, {max(1,n)}]=fixed_new()',
                f'var ends: FixedArray[u32, {len(ends)}]=fixed_new()',
                f'var names: FixedArray[u8, {len(text)}]=fixed_new()',
                f'var dst: FixedArray[u8, {max(1,len(dst))}]=fixed_new()',
                'ends[0]=9','ends[1]=20','let prefix='+literal(prefix),
                'for j in 0..<20:','\tnames[j]=prefix[j]']
        call=f'cli_inert_publish(pairs: pairs.as_slice().take({len(pairs)}), starts: starts.as_slice(), taken: 2, edit names: names.as_mut_slice(), edit ends: ends.as_mut_slice(), edit order: order.as_mut_slice(), edit ids: ids.as_mut_slice(), edit dst: dst.as_mut_slice())'
        for buf,limit in [('names',len(text)),('ends',len(ends)),('order',n),('ids',n),('dst',len(dst))]:
            if n:
                short=call.replace(buf+'.as_mut_slice()',buf+f'.as_mut_slice().take_mut({limit-1})')
                lines+=[f'if {short}!=-1: return false']
        lines+=[f'if {call}!={(n<<32)+len(dst)}: return false']
        for name,values in [('ids',ids),('order',order),('ends',ends)]:
            lines+=[f'if {name}[{j}]!={v}: return false' for j,v in enumerate(values)]
        if dst: lines+=[f'if not dst.as_slice().eq_at(0,{literal(dst)}): return false']
        lines+=[f'if not names.as_slice().eq_at(0,{literal(text)}): return false']
        lines+=[f'if {call.replace("taken: 2","taken: 999")}!=-2: return false',
                'ends[1]=999',f'if {call}!=-2: return false']
        code+=test('publish_'+str(i),lines)
    return code.replace('\tfacets no_gc, fuel\n','')


def binding_edges():
    # A caller can start with an empty namespace. Invalid term IDs and
    # malformed UTF-8 cannot originate from Rust's typed Signature/str.
    lines=['var pairs: FixedArray[u32, 1]=fixed_new()',
           'var starts: FixedArray[u32, 2]=fixed_new()',
           'var names: FixedArray[u8, 64]=fixed_new()',
           'var ends: FixedArray[u32, 2]=fixed_new()',
           'var order: FixedArray[u32, 1]=fixed_new()',
           'var ids: FixedArray[u32, 1]=fixed_new()',
           'var dst: FixedArray[u8, 128]=fixed_new()']
    call='cli_inert_publish(pairs: pairs.as_slice(), starts: starts.as_slice(), taken: 0, edit names: names.as_mut_slice(), edit ends: ends.as_mut_slice(), edit order: order.as_mut_slice(), edit ids: ids.as_mut_slice(), edit dst: dst.as_mut_slice())'
    lines+=[f'if {call}!=0: return false',
            'starts[1]=1','pairs[0]=4294967295',f'if {call}!=-2: return false',
            'pairs[0]=1835133','names[0]=255','ends[0]=1',
            f'if {call.replace("taken: 0","taken: 1")}!=-2: return false',
            'pairs[0]=1900543',f'if {call}!=-2: return false']
    return test('reservation_boundary',lines).replace('\tfacets no_gc, fuel\n','')
