"""Replay each distinct private call, retaining the fixture provenance."""
from collections import Counter,defaultdict
from pathlib import Path
import gzip,json,os

file=Path("oracle/fixtures.json.gz")

def harvest(work,refresh):
    cases=defaultdict(set)
    counts=Counter()
    for line in (work/'capture.jsonl').open():
        case,op,flags,args,result=json.loads(line)
        cases[json.dumps([op,flags,args,result],ensure_ascii=False)].add(case)
        counts[op]+=1
    rows=[json.loads(k)+[sorted(cases[k])] for k in sorted(cases)]
    assert rows and {'route_turn','checkpoint','request_template','transaction','delivery','inspector','reply'}<=counts.keys()
    if refresh:
        file.write_bytes(gzip.compress(json.dumps(rows,ensure_ascii=False).encode(),mtime=0))
    if rows!=load():
        raise RuntimeError('Captured private calls differ from the committed Rust vectors')
    return dict(calls=counts,distinct=len(rows),cases=sorted(set().union(*cases.values())))

def load():
    return json.loads(gzip.decompress(file.read_bytes()))

labels={
  'runtime':'writes scheduled',
  'gate':'keyed count gate mounted stand',
  'request_template':'source writes scheduled',
  'checkpoint':'source late instances',
  'route_turn':'source visit local keyed',
  'guard_gates':'source cycle keyed pages',
  'delivery':'s',
  'transaction':'wired local',
  'inspector':'json',
  'omitted':'source',
  'local_rows':'present fetch resource mutation',
  'reply':'source host replies cause',
  'host_emit':'flags',
}

def tests(rows,lit):
    # Cover the constant-backed API with captured, unedited browser inputs.
    import re
    source=Path('assets.lsrk').read_text()
    literal=re.search(r'WEB_MUTATION_RUNTIME: Slice\[u8\]\s*=\s*(b".*")',source).group(1)
    import ast
    runtime=ast.literal_eval(literal).decode()
    extra=[['runtime',f,[],ans,case] for op,f,a,ans,case in rows
           if op=='request_template' and a==[runtime]]
    assert extra
    rows=rows+extra
    values={}
    def const(s):
        if len(s)<30: return lit(s)
        if s not in values: values[s]='WEB_MUTATION_TEST_'+str(len(values))
        return values[s]
    cases=[]
    for i,(op,f,args,answer,_) in enumerate(rows):
        want=next(iter(answer.values()))
        length=len(want.encode())
        size=max([length,len(runtime.encode()) if op=='runtime' else 0]+[len(a.encode()) for a in args])+512
        start=[f'pub fn test_web_mutation_{op}_{i}() -> bool:', 'facets fuel',
               f'var buf: FixedArray[u8, {size}]=fixed_new()']
        text=[const(s) for s in args]
        if op=='request':
            names=args[2:]
            start.append(f'var ends: FixedArray[u32, {max(len(names),1)}]=fixed_new()')
            start.append(f'var scratch: FixedArray[u8, {size}]=fixed_new()')
            for j in range(len(names)): start.append(f'ends[{j}]={len("".join(names[:j+1]).encode())}')
            inputs=[f'method: {text[0]}',f'url: {text[1]}',f'names: {const("".join(names))}',
                    f'ends: ends.as_slice().take({len(names)})',f'body: {f[0]}','edit scratch: scratch.as_mut_slice()']
        else:
            if op=='inspector': f=[]
            data=f+text if op in ('gate','local_rows') else text+f
            keys=labels[op].split()
            assert len(data)==len(keys)
            inputs=[f'{k}: {v}' for k,v in zip(keys,data)]
        if op!='delivery': inputs.append('edit dst: buf.as_mut_slice()')
        call='web_mutation_'+op+'('+', '.join(inputs)+')'
        if 'Err' in answer:
            start+=['let code='+call,'if code> -10: return false','let n=web_mutation_error(code:, edit dst: buf.as_mut_slice())']
        else: start+=['let n='+call]
        start.append(f'return n=={length} and buf.as_slice().eq_at(0, {const(want)})')
        cases.append('\n\t'.join(start)+'\n')
    return '\n'.join([f'const {name}: Slice[u8]={lit(s)}' for s,name in values.items()]+cases)

def matrix_rows():
    return json.loads(gzip.decompress(Path('oracle/matrix.json.gz').read_bytes()))
