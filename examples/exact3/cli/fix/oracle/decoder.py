import json,shutil
from pathlib import Path

def compare(run,oracle,w):
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('    fn fix(')]+'}\n')
    shutil.copy(oracle/'adapter/decode.rs',w)
    shutil.copy(oracle/'decode_cases.rs',w)
    run.link(w/'decode_cases.rs','decode','-L','.','-lstatic=manual')
    rows=run.run(w/'decode').splitlines(True)
    counts=json.loads(rows.pop())
    assert sum(counts.values())==1000000 and min(counts.values())>0
    assert ''.join(rows).encode()==(oracle/'decoded.jsonl').read_bytes()
    run.report['decoder']=counts
    print('Compared typed records',counts,flush=True)

# Only for expected bytes. The input on the left is the original JSON,
# the value on the right is the Rust oracle's normalized typed result.
def encode(code,x):
    from order import words,string
    from struct import pack
    if x is None:return words(5)
    head=words(code)
    if code==1:return head+string(x)
    if code==2:return head+pack('<Q',x)
    if code>=20:
        child=1 if code==29 else code-10
        return head+words(len(x))+b''.join(encode(child,v) for v in x)
    if code in (6,7,8):
        labels={6:['finding','usage','environment','internal'],7:['error','warning'],
                8:['machine-applicable','possibly-wrong','none']}
        return head+words(labels[code].index(x)+1)
    if code==15:
        if x['kind']=='command':return head+words(0)+encode(29,x['argv'])
        assert x['kind']=='edit'
        return head+words(1)+encode(26,x['files'])
    layout={
        10:('id class severity message range lost expected actual related host_fact fixes doc consequences',
            [1,6,7,1,11,1,1,1,22,13,24,1,20]),
        11:('file start end line column',[1,2,2,2,2]),
        12:('range note',[11,1]),
        13:('host fact',[1,1]),
        14:('title applicability action',[1,8,15]),
        16:('file revision replacements',[1,1,27]),
        17:('start end text',[2,2,1])
    }
    names,types=layout[code]
    assert set(names.split())==set(x)
    return head+b''.join(encode(t,x[k]) for k,t in zip(names.split(),types))

def vectors(oracle):
    for line in (oracle/'decoded.jsonl').read_text().splitlines():
        code,s,value=json.loads(line)
        yield code,s.encode(),encode(code,value) if value is not None else b''

def replay(oracle):
    from replay import lit
    lines=[(oracle/'decode.lsrk').read_text()]
    for i,(code,s,data) in enumerate(vectors(oracle)):
        lines.append(f"""pub fn test_xcli_decode_{i}() -> bool:
	facets fuel
	return xcli_f_decode_test(s: {lit(s)}, code: {code}, expected: {lit(data)})""")
    return '\n'.join(lines)+'\n'

def wasm(oracle,w):
    rows=[[code,list(s),list(data)] for code,s,data in vectors(oracle)]
    (w/'typed.json').write_text(json.dumps(rows))

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('diagnostic schema','code: as_u64(code)','code: 29',12),
        ('high word','value>>32','value>>31',13),
        ('low word','x: as_u32(value)','x: as_u32(value)+%1',13),
        ('class','x: dg_class(b:, a: value)','x: 1',13),
        ('severity tag','x: dg_severity(b:, a: value)','x: 1',13),
        ('applicability','x: dg_level(b:, a: value)','x: 0',12),
        ('edit variant','b"edit"','b"eDit"',12),
        ('command variant','var tag: u32=0','var tag: u32=1',16),
        ('array length','count+=1','count+=2',17),
        ('optional','x: code)','x: code+1)',17),
        ('arguments','code!=29','code!=30',99),
        ('children','if next!=0:', 'if next==root:',17),
    ]
    return refuse(run,body,tests,['decode'],[(name,a,b,'decode_'+str(i)) for name,a,b,i in seeds],12)
