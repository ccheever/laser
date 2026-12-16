"""One independent source change per call graph. A build failure never counts."""
from stage import work, os, subprocess
import re
seeds = [
    ('scans',11,'r.numbers=r.numbers+1','r.numbers=r.numbers+2'),
    ('skip-conversion',11,'if not convert: return 0','if false: return 0'),
    ('sign',30,'return bits|0x8000000000000000','return bits'),
    ('grammar',230,'if first==r.at:', 'if false:'),
    ('json-depth',90,'depth>=127','depth>=126'),
    ('pointer-depth',256,'depth>127','depth>126'),
    ('strict-index',251,'size>1 and b[at]==48','false'),
    ('pointer-escape',258,'if b[i]==49: c=47','if b[i]==49: c=48'),
    ('flat-slot',260,'r.slot=i','r.slot=i+1'),
    ('graphql',140,'if twice:', 'if false:'),
    ('credit',169,'if r.nodes<as_u64(n)','if r.nodes<=as_u64(n)'),
    ('string-copy',30,'r.copied=r.copied+as_u64(hi)','r.copied=r.copied+as_u64(hi)+1'),
]
more=[
    ('conflict',432,'if not fetch_same_shape(', 'if fetch_same_shape('),
    ('invalid-path',416,'if role!=1: return 0', 'if false: return 0'),
    ('surrogate',359,'if width>0:', 'if width>4:'),
    ('byte-credit',399,'r.bytes<as_u64(size)', 'r.bytes<=as_u64(size)'),
    ('page-limit',170,'if t[7]==3: return 1', 'if t[7]==3: return 2'),
    ('page-report',173,'if not report:', 'if report:'),
    ('page-maximum',171,'if t[7]==4: return 3', 'if t[7]==4: return 4'),
    ('cursor-kind',295,'if t[17]!=0: return 1', 'if t[17]!=0: return 0'),
    ('retry','capacity','r.err=2\n\t\treturn 0','r.err=1\n\t\treturn 0'),
    ('place',121,'if w[w[v+1]+2*i+1]==0:', 'if w[w[v+1]+2*i+1]!=0:'),
    ('remap',122,'if not moved: return fetch_places','if moved: return fetch_places'),
    ('overflow',10,'if value!=0 and scale>308:', 'if value!=0 and scale>308: return 0\n\tif false:'),
    ('link-anchor','link_313','if next and own:', 'if next:'),
    ('link-duplicate','link_330','if h.found: return 2','if h.found: return 1'),
    ('link-fragment','link_331','!=ref.len: return 3','!=ref.len: return 1'),
    ('link-origin','link_323','if not fetch_same(x: clean.take(a)', 'if fetch_same(x: clean.take(a)'),
    ('link-port','link_318','value!=fetch_default_port(kind)', 'value==fetch_default_port(kind)'),
    ('cursor','cursor_275','dst[n]=38','dst[n]=63'),
    ('request-escape','request_0','dst[n]=37','dst[n]=38'),
    ('request-secret','request_10','if w[14]==0:', 'if w[14]!=0:'),
    ('request-crlf','request_6','or dst[j]==10','or dst[j]==11'),
    ('request-serving','request_30','b"serving"', 'b"servinx"'),
    ('request-graphql','request_20','let graph=fetch_same', 'let graph=not fetch_same'),
    ('request-body','request_15','if w[11]!=0:', 'if w[11]==0:'),
]
diagnostic_seeds=[
    ('failure-record','failure_0','if page:', 'if not page:'),
    ('diagnostic-limit','diagnostic_171','if maximum!=0:', 'if maximum==0:'),
    ('diagnostic-error','diagnostic_174','if graphql:', 'if false:'),
    ('diagnostic-missing','diagnostic_175','root: 0, path:)==JV_END','root: 0, path:)!=JV_END'),
]

def batch(src,tests,mutants,diag=False):
    """Clone each changed function and its callers. Keep other functions shared."""
    if diag:
        pos=src.index('fn fetch_envelope')
        prefix,src=src[:pos],src[pos:]
    else:
        prefix=''
    pattern=r'(?m)^(?:pub )?fn (fetch_\w+)\('
    funcs={}
    for m in re.finditer(pattern,src):
        body=re.split(r'\n(?=\S)',src[m.start():],1)[0]
        funcs[m[1]]=body.removeprefix('pub ')
    result=prefix+src
    expected={}
    for i,(name,key,before,after) in enumerate(mutants):
        test='test_fetch_'+('vector_'+str(key) if isinstance(key,int) else key)
        mark='@export_abi\npub fn '+test+'('
        body=mark+tests.split(mark,1)[1].split('@export_abi')[0]
        changed=next(k for k,v in funcs.items() if before in v)
        path=set()
        def visit(f):
            if f in path: return
            path.add(f)
            for x in re.findall(r'\b(fetch_\w+)\(',funcs.get(f,body)):
                if x!=f: visit(x)
        visit(test)
        assert changed in path,name
        names={changed}
        while True:
            new={k for k in path if any(x+'(' in funcs.get(k,body) for x in names)}
            if new<=names: break
            names|=new
        def renamed(m):return f'{m[1]}_m{i}' if m[1] in names else m[1]
        for k,v in [*funcs.items(),(test,body)]:
            if k not in names: continue
            if k==changed:v=v.replace(before,after,1)
            result+='\n\n'+re.sub(r'\b((?:test_)?fetch_\w+)\b',renamed,v)
        expected[name]=test+f'_m{i}'
    path=work/('diag_mutants.lsrk' if diag else 'mutants.lsrk')
    path.write_text(result+'\n')
    p=subprocess.run([os.environ['LASER'],'test',path,*(['--target=native64'] if diag else [])],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(path.stem+'.log')).write_text(p.stdout)
    refused=set(re.findall(r'FAIL (test_fetch_\w+): pilot=Ok\(0\).* 0 0`.* 0 0`',p.stdout))
    if not p.returncode or refused!=set(expected.values()):
        print(p.stdout[-3000:],flush=True)
        raise RuntimeError(set(expected.values())-refused)
    print(len(expected),'mutations refused by all three arms',flush=True)
    return expected
