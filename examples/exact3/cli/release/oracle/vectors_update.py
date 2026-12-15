import json
from replay import lit
from vectors_verify import word,field,argv

def diagnostic(row):
    f,=row['fixes']
    assert f['applicability']=='none' and f['action']['kind']=='command'
    raw=field(row['id'])+field(row['message'])+field(row['lost'])+field(f['title'])+argv(f['action']['argv'])
    raw+=word(0) if row['actual'] is None else word(1)+field(row['actual'])
    if row['id']=='toolchain.head-old':raw+=field(row['doc'])
    return raw

def cases(oracle):
    for i,(bits,mode,trace,value,text,findings,nxt,files) in enumerate(map(json.loads,(oracle/'update.jsonl').read_text().splitlines())):
        assert not nxt and not files
        args=[bits,0,0,0,'','','']
        if trace:
            if 'update' in trace:
                cwd,origin,check=trace['update']
                assert cwd=='work' and origin=='origin'
                op=5 if check else 6
            else:
                origin,anchor,pages,write=trace['catalog']
                assert not write and origin=='origin'
                op=['work','environment','work/root.1.txt'].index(anchor)+7+3*pages
            yield [f'ask_{i}',*args,list(word(op))]
            if 'error' in trace:
                code,reason,remedy=trace['error']
                args=[bits,2,0,int(remedy is not None),code,reason,remedy or '']
            else:args=[bits,1,int(bool(value.get('head_age_warning'))),0,'','','']
        out=word(0 if value is None else 14 if findings else 13)
        if findings:
            d,=findings
            out+=diagnostic(d)
        yield [f'finish_{i}',*args,list(out)]

def replay(oracle):
    parts=[(oracle/'update_vectors.lsrk').read_text()]
    for label,bits,phase,age,has,code,reason,remedy,expected in cases(oracle):
        parts.append(f"""pub fn test_xcli_update_{label}() -> bool:
	facets fuel
	return xcli_update_test(bits: {bits},phase: {phase},age: {age},has: {has},code: {lit(code)},reason: {lit(reason)},remedy: {lit(remedy)},expected: {lit(bytes(expected))})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'update.json').write_text(json.dumps(list(cases(oracle))))
