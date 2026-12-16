from pathlib import Path
import json,struct
from replay import lit
from vectors_fmt import words,string

def wide(*values):
    return struct.pack('<'+'Q'*len(values),*values)

def data(oracle):
    plans,frames=json.loads((oracle/'context-inputs.json').read_text())
    results=[r for r in map(json.loads,(oracle/'context.jsonl').read_text().splitlines()) if r[1]!='missing']
    assert len(results)==len(frames)
    fixtures={}
    for name,(p,strings,pool,extra,names,paths,text,files) in plans.items():
        fixtures[name]=[words(*p),bytes(strings),bytes(pool),words(*extra),bytes(names),bytes(paths),bytes(text),words(*files)]
    cases=[]
    for (case,key,host,ids,requests,points),(program,label,platform,word,locations) in zip(frames,results):
        assert (program,platform,word or '')==(case,host,key)
        if case=='commands' and key=='command.copyText':
            assert len(locations)==(4 if host=='preview' else 3),locations
        if case=='locale' and key in ('stdlib.t','table.texts'):assert locations
        if requests[0]==3:
            assert len(locations)==2
            for path,loc in locations:
                name=Path(path).stem
                for root in ['','demo','demo/']:
                    value=(root.rstrip('/')+'/' if root else '')+path
                    cases.append(('locale',[root.encode(),name.encode(),string(value)+words(loc['start'],loc['end'],loc['line'],loc['column'])]))
            locations=[]
        raw=fixtures[case][5]
        files=plans[case][-1]
        labels=[raw[i:i+n].decode() for i,n,_,_ in zip(*[iter(files)]*4)]
        expected=b''
        for name,loc in locations:
            index,=[i for i,path in enumerate(labels) if path==name or path.endswith('/'+name)]
            assert loc['file']==name
            expected+=words(index,loc['start'],loc['end'],loc['line'],loc['column'])
        cases.append(('query',[case,key.encode(),host.encode(),words(*ids),wide(*requests),words(*points),expected]))
    keys=string('node.text')+wide(2)+string('regions.container')+wide(3)+string('table.texts')+wide(2**64-1)
    sites=string('absent')+string('node.text')+string('table.texts')
    cases.append(('next',[keys,sites]))
    return fixtures,cases

def replay(oracle):
    fixtures,cases=data(oracle)
    code=[(oracle/'context_vectors.lsrk').read_text()]
    for case,fields in fixtures.items():
        for i,v in enumerate(fields):code.append(f'const XC_{case}_{i}: Slice[u8]={lit(v)}')
    for i,(op,row) in enumerate(cases):
        if op=='query':
            case,key,host,ids,req,points,expected=row
            p,text,pool,extra,names,paths,source,files=[f'XC_{case}_{j}' for j in range(8)]
            q=f'xcli_cv_query(key: {lit(key)},host: {lit(host)},sites: {lit(ids)},plan: {p},text: {text},pool: {pool},cols: {extra},names: {names},expected: {lit(req)})'
            r=f'xcli_cv_ranges(route: {req[0]},paths: {paths},text: {source},source: {files},points: {lit(points)},expected: {lit(expected)})'
            body=q+' and '+r
        elif op=='locale':
            body=f'xcli_cv_locale(root: {lit(row[0])},name: {lit(row[1])},expected: {lit(row[2])})'
        else:body=f'xcli_cv_next(keys: {lit(row[0])},sites: {lit(row[1])})'
        code.append(f'pub fn test_xcli_context_{i}() -> bool:\n\tfacets fuel\n\treturn {body}')
    return '\n'.join(code)+'\n'

def edges(oracle):
    code=[(oracle/'context_edges.lsrk').read_text().replace('@export_abi\n','')]
    for name in ('plan','nodes','ranges'):
        code.append(f'pub fn test_xcli_edge_{name}() -> bool:\n\tfacets fuel\n\treturn xcli_edge_{name}()')
    return '\n'.join(code)+'\n'

def wasm(oracle,w):
    (w/'context.json').write_text(json.dumps(data(oracle),default=list))
