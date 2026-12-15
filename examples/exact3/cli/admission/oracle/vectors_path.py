import json
from replay import lit
from vectors_fmt import words

def cases(oracle):
    for kind,*data in map(json.loads,(oracle/'paths.jsonl').read_text().splitlines()):
        if kind=='path':
            base,path,relative,actual=data
            yield ['path',base,path,relative is not None,relative or '']
            if base=='paths' and path=='alias/child':
                assert actual=='long/directory/child'
                yield ['reply',path,'/w/paths/long/directory/child','paths',1,'']
                yield ['reply',path,'/w/paths/long/directory/child','/w/paths',2,actual]
            elif relative is None and actual==path:
                if base=='missing':yield ['reply',path,'','',3,actual]
                if base=='alias' and path=='paths':yield ['reply',path,'/w/paths','/w/paths/long/directory',2,actual]
        elif kind=='key':
            key,style,wire=data
            yield ['key',key,style,4294967295 if wire is None else wire]
        else:
            assert kind=='span'
            src,line,col,last,range=data
            if range:
                name,loc=range
                assert name=='app.contract' and loc['file']==name
                dst=words(loc['start'],loc['end'],loc['line'],loc['column'])
            else:dst=b''
            yield ['span',src,line,col,last,list(dst)]

def replay(oracle):
    names=dict(path='cwd path relative expected',reply='original path cwd phase expected',
               key='key style expected',span='src line col last expected')
    def k(v):
        if isinstance(v,list):return lit(bytes(v))
        if isinstance(v,str):return lit(v)
        return str(v).lower()
    parts=[(oracle/'path_vectors.lsrk').read_text()]
    parts.append((oracle/'style_edges.lsrk').read_text().replace('@export_abi\n',''))
    parts.append('pub fn test_xcli_path_alias() -> bool:\n\tfacets fuel\n\treturn xcli_style_edges()')
    indices={}
    for kind,*v in cases(oracle):
        keys=names[kind].split()
        assert len(v)==len(keys)
        i=indices.get(kind,0)
        indices[kind]=i+1
        args=', '.join(key+': '+k(value) for key,value in zip(keys,v))
        parts.append(f"""pub fn test_xcli_path_{kind}_{i}() -> bool:
	facets fuel
	return xcli_d_{kind}_test({args})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'paths.json').write_text(json.dumps(list(cases(oracle))))
