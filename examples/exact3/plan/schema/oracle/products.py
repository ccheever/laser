"""Run both real build executables against the same declaration edits."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
from validate import cases, ACCEPTED
from collections import Counter

# Both emitters write a restricted Rust vocabulary. Keep multiplicity (e.g.
# name() on different enums) and compare the wire discriminants and fields.
def surface(text):
    source=re.sub(r'(?m)^\s*//[^\n]*','',text)
    items=Counter(re.findall(r'\bpub\s+(?:const\s+)?(struct|trait|fn|type|const|enum|mod)\s+(\w+)',source))
    constants={}
    def compact(s):
        return re.sub(r'\s+','',s).rstrip(',')
    for m in re.finditer(r'\bpub\s+const\s+(\w+)\s*:\s*([^=]+)=\s*([^;]+);',source):
        name,kind,value=m.groups()
        if name=='ALL':
            owner=re.findall(r'\bimpl\s+(\w+)\s*\{',source[:m.start()])[-1]
            name=owner+'::ALL'
            kind=re.sub(r'\bSelf\b',owner,kind)
            value=re.sub(r'\bSelf\b',owner,value)
        assert name not in constants,name
        value=compact(value).replace(',]',']')
        if re.fullmatch(r'0x[\da-fA-F_]+|[\d_]+',value):
            value=str(int(value,0))
        constants[name]=(compact(kind),value)
    assert len(constants)==sum(n for (k,_),n in items.items() if k=='const')
    assert {'FORMAT_VERSION','FORMAT_DIGEST','MAGIC','Opcode::ALL','Stdlib::ALL'}<=constants.keys()
    shapes={}
    for kind,name,fields in re.findall(r'\bpub\s+(struct|enum)\s+(\w+)\s*\{([^{}]*)\}',source):
        if name in ('Rows','RowsIter'): continue
        shapes[name]=(kind,compact(fields))
    assert {'Opcode','Stdlib','Plan','NodesRow','BindingsRow'}<=shapes.keys()
    return items,constants,shapes

def compare_api(stock,actual):
    items,a,x=surface(stock)
    got,b,y=surface(actual)
    # Only the partial row adapter supplies these stock items externally.
    external=Counter([('trait','Row'),('struct','Rows'),('enum','RowsIter')]+
        [('fn',n) for n in ('get','is_empty','iter','len','to_mut','is_lent')])
    assert items-got==external and got-items==Counter({('fn','name'):1}),(items-got,got-items)
    assert a==b,[(k,a.get(k),b.get(k)) for k in a.keys()|b.keys() if a.get(k)!=b.get(k)][:2]
    assert x==y,[(k,x.get(k),y.get(k)) for k in x.keys()|y.keys() if x.get(k)!=y.get(k)][:2]
    return dict(stock_items=sum(items.values()),hosted_items=sum(got.values()),constants=len(a),
                shapes=len(x),format_digest=a['FORMAT_DIGEST'][1],
                stock=hashlib.sha256(stock.encode()).hexdigest(),hosted=hashlib.sha256(actual.encode()).hexdigest())

def pin_and_controls(work):
    stock=(work/'driver-stock-base/format.rs').read_text()
    actual=(work/'driver-actual-base/format.rs').read_text()
    summary=compare_api(stock,actual)
    faults={
        'digest':re.sub(r'(pub const FORMAT_DIGEST\s*:\s*u64\s*=)[^;]+;',r'\g<1>0;',actual),
        'method':actual.replace('pub fn each_code(', 'pub fn missing_each_code('),
        'field':actual.replace('pub kernel_schema_digest:u64', 'pub kernel_schema_digest:u32'),
    }
    for name,altered in faults.items():
        assert altered!=actual,name
        try:
            compare_api(stock,altered)
        except AssertionError:
            continue
        raise AssertionError('accepted format.rs mutation '+name)
    return dict(public_api=summary,refused=list(faults))

def cause(stderr):
    # Keep the cause including interpolated names. Panic locations and the
    # assertion macro's left/right dump are compiler implementation details.
    message=stderr.split('panicked at ',1)[1].split('\n',1)[1]
    message=message.split('\nnote: run with ',1)[0].split('\n  left: ',1)[0].rstrip('\n')
    # These three expect() prefixes are build.rs text. The chained
    # platform/serde errors following them are external library details.
    for prefix in ('read tables/format.json','format.json parses','format.json shape'):
        if message.startswith(prefix+': '): return prefix
    return re.sub(r'^assertion `left == right` failed: ', '', message)

def compare(work,rust):
    folder=work/'products'
    tables=folder/'plan/tables'
    tables.mkdir(parents=True,exist_ok=True)
    if not (folder/'kernel').exists():
        (folder/'kernel').symlink_to(rust/'kernel')
        (tables/'collection.json').symlink_to(rust/'plan/tables/collection.json')
    source=json.loads((work/'format.json').read_bytes())
    checked={}
    for label,schema in cases(source):
        (tables/'format.json').write_text(json.dumps(schema,separators=(',',':'),ensure_ascii=False))
        results=[]
        traces=[]
        for binary in ['stock_build','traced_build']:
            dest=folder/binary
            dest.mkdir(exist_ok=True)
            for f in dest.glob('*.rs'): f.unlink()
            p=subprocess.run([work/binary,'actual','base'],cwd=tables.parent,
                env=dict(os.environ,OUT_DIR=str(dest),RUST_BACKTRACE='0'),
                capture_output=True,text=True,timeout=60)
            assert p.returncode==(0 if label in ACCEPTED else 101),(label,binary,p.stderr[-500:])
            results.append(cause(p.stderr) if p.returncode else (dest/'format.rs').read_text())
            events=p.stdout.splitlines()
            if binary=='traced_build' and not p.returncode:
                assert json.loads(events.pop())
            traces.append((events, {f.name:f.read_bytes() for f in dest.glob('*.rs') if f.name!='format.rs'}))
        assert traces[0]==traces[1],(label,[sorted(files) for _,files in traces])
        if label in ACCEPTED:
            checked[label]=compare_api(*results)
        else:
            assert results[0]==results[1],(label,results)
            checked[label]=results[0]
    assert set(ACCEPTED)=={name for name,result in checked.items() if isinstance(result,dict)}
    assert len({checked[label]['format_digest'] for label in ACCEPTED})>1
    return checked

if __name__=='__main__':
    import sys
    print(json.dumps(compare(Path(sys.argv[1]),Path(os.environ['RUST_TREE']))))
