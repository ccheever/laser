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
