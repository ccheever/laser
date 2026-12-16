"""Recheck each non-equivalent survivor against its additional focused test."""
from pathlib import Path
import csv,hashlib,json,os,re,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
group=Path(os.environ['group'])
oracle=group/'oracle'
def rows(path):
    with path.open() as f:
        yield from csv.DictReader(f,delimiter='\t')
def signature(row):
    return tuple(row[k] for k in ['file','line','was','became'])
def key(row):
    return '\t'.join(signature(row))
def variants(row):
    name,ln,old,new=signature(row)
    src=Path('norm.lsrk').read_text()
    original=(group/name).read_text()
    assert src.count(original)==1
    lines=original.splitlines(True)
    idx=int(ln)-1
    line=lines[idx]
    assert line.strip().startswith(row['source'].strip()),row
    token=re.escape(old)
    if old.isidentifier() or old.isnumeric():
        token=r'\b'+token+r'\b'
    elif old in ('<','>'):
        token+=r'(?![=])'
    for m in re.finditer(token,line):
        lines[idx]=line[:m.start()]+new+line[m.end():]
        yield src.replace(original,''.join(lines))
def targets(name):
    skip={signature(r) for r in rows(group/'mutation-survivors.tsv') if r['reason'].strip()}
    return {key(r):r for r in rows(Path('mutations')/(name+'.tsv'))
            if r['result']=='SURVIVED' and signature(r) not in skip}
def digest(src):
    return hashlib.sha256((os.environ['K_PIN']+'\n'+src).encode()+Path(__file__).read_bytes()).hexdigest()
def run(pair):
    label,src=pair
    code=digest(src)
    path=Path('followup')/code
    path.mkdir(parents=True,exist_ok=True)
    (path/'norm.lsrk').write_text(src)
    fn,=re.findall(r'^pub fn (test_cs_norm_\w+)\(',src,re.M)
    (path/'guard.c').write_text('#include "abi/norm.h"\nint main(void){_Bool ok=0;'
        +'if(laser_'+fn+'(&ok)) return 2; return !ok;}\n')
    subprocess.run([os.environ['LASER'],'build','norm.lsrk','--dev','--lean','--force-all-checks',
                    '--emit-abi','abi','--static-lib','libnorm.a'],cwd=path,check=True,stdout=(path/'build.log').open('w'))
    subprocess.run(['cc','-I.','-ffp-contract=off','guard.c','libnorm.a','-lm','-o','guard'],cwd=path,check=True)
    result=subprocess.run(['./guard'],cwd=path,timeout=60)
    assert result.returncode in (0,1,2),result
    print(label,code[:8],result.returncode,flush=True)
    return code,result.returncode
def collect(names):
    samples={}
    for name in names:
        cases=targets(name)
        if not cases:continue
        test='\n'+(oracle/'guards'/name).read_text()
        samples[name]=[Path('norm.lsrk').read_text()+test]
        for label,row in cases.items():
            samples[label]=[s+test for s in variants(row)]
            assert samples[label],row
    return samples
def check(names,refresh=False):
    samples=collect(names)
    cached=oracle/'guards.json'
    known=json.loads(cached.read_text()) if cached.exists() else {}
    out=Path('guards-run.json')
    if refresh and out.exists():known.update(json.loads(out.read_text()))
    pending={digest(s):(label,s) for label,vs in samples.items() for s in vs if digest(s) not in known}
    with ThreadPoolExecutor(max_workers=2) as pool:
        for code,status in pool.map(run,pending.values()):
            known[code]=status
            out.write_text(json.dumps(known,indent=2,sort_keys=True)+'\n')
    for label,vs in samples.items():
        statuses=[known[digest(src)] for src in vs]
        assert all((s!=0)==('\t' in label) for s in statuses),(label,statuses)
    if not refresh:
        out.write_text(json.dumps({digest(s):known[digest(s)] for vs in samples.values() for s in vs},indent=2,sort_keys=True)+'\n')
    print(sum('\t' in label for label in samples),'distinct survivor signatures refused')
if __name__=='__main__':
    check(sys.argv[1:] or (group/'sources.txt').read_text().split(),bool(sys.argv[1:]))
