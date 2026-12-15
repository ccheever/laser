"""Compare complete site trees, including paths and all file contents."""
import hashlib, os, tempfile
from pathlib import Path
from integrate import install, suite
from prepare import prepare, work, regions

def publish(label, dest):
    path=regions/'data_split.rs'
    original=path.read_bytes()
    try:
        path.write_bytes(original+b'\n'+Path('oracle/sites.rs').read_bytes())
        os.environ['SPLIT_SITES']=str(dest)
        return suite(label,['-p','exact-static-web','--lib','web_split_publish_sites'])
    finally:
        path.write_bytes(original)
        del os.environ['SPLIT_SITES']

def compare():
    results={}
    with tempfile.TemporaryDirectory(dir=work) as temp:
        a,b=Path(temp)/'adapted',Path(temp)/'rust'
        a.mkdir()
        b.mkdir()
        install()
        try:
            results['sites']=publish('sites',a)
        finally:
            prepare()
        results['original-sites']=publish('original-sites',b)
        if any(r['code'] for r in results.values()): return results
        def paths(root):
            return {p.relative_to(root) for p in root.rglob('*') if p.is_file()}
        x,y=paths(a),paths(b)
        mismatches=sorted(str(p) for p in x^y)
        sites={}
        for i in range(5):
            h=hashlib.sha256()
            n=size=0
            for p in sorted(x&y):
                if p.parts[0]!=str(i): continue
                lhs,rhs=(a/p).read_bytes(),(b/p).read_bytes()
                if lhs!=rhs: mismatches.append(str(p))
                n+=1
                size+=len(lhs)
                h.update(str(p).encode()+b'\0'+hashlib.sha256(rhs).digest())
            if not n: mismatches.append('no files in site '+str(i))
            sites[i]=dict(files=n,bytes=size,reference=h.hexdigest())
        results['sites'].update(trees=sites,mismatches=mismatches)
        if mismatches: results['sites']['code']=1
    return results
