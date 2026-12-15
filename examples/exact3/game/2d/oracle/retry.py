"""Recheck kmutate survivors after extending the oracle.

Run from the crate with one or more kmutate --out tables as arguments.
The tool omits the column. Try every matching token on that line.
"""
from pathlib import Path
import csv, os, re, shutil, subprocess, sys, tempfile

root=Path.cwd()
dst=Path(tempfile.mkdtemp(prefix='g2.retry.',dir=os.environ['CARGO_TARGET_DIR']))
print('Logs in',dst,flush=True)
base=dst/'base'
shutil.copytree(root,base)
def invoke(name,file):
    cmd=['./check.sh','mutant']
    with (dst/name).open('w') as log:
        p=subprocess.run(cmd,env=dict(os.environ,G2_MODULE=file),cwd=base,stdout=log,stderr=subprocess.STDOUT)
    return p.returncode
def stamp(r):
    return tuple(r[k] for k in ['file','line','was','became'])
exceptions=list(csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t'))
dismissed={stamp(r) for r in exceptions if not r.get('column')}
specific={(stamp(r),int(r['column'])) for r in exceptions if r.get('column')}
seen=set()
failures=[]
groups={}
for path in sys.argv[1:]:
    for r in csv.DictReader(open(path),delimiter='\t'):
        if r['result']=='SURVIVED' and stamp(r) not in dismissed:
            groups.setdefault(r['file'],[]).append(r)
for file,rows in sorted(groups.items()):
    code=(root/file).read_text().splitlines(keepends=True)
    assert not invoke('base-'+file,file),file
    for r in rows:
        assert file==r['file']
        idx=int(r['line'])-1
        old,new=r['was'],r['became']
        line=code[idx]
        assert line.strip()==r['source'],line
        pattern=re.escape(old)
        if old in ['<','>']: pattern=r'(?<![<>=-])'+pattern+r'(?![=<>])'
        if old.isalnum(): pattern=r'(?<![\w.])'+pattern+r'(?![\w.])'
        found=list(re.finditer(pattern,line))
        assert found,r
        for match in found:
            if (stamp(r),match.start()+1) in specific: continue
            end=match.end()
            if new=='(removed)' and line[end]==' ': end+=1
            changed=line[:match.start()]+('' if new=='(removed)' else new)+line[end:]
            key=(file,idx,changed)
            if key in seen: continue
            seen.add(key)
            (base/file).write_text(''.join(code[:idx]+[changed]+code[idx+1:]))
            name=str(len(seen))
            result=invoke(name,file)
            print(file,idx+1,match.start()+1,repr(old),repr(new),'refused' if result else 'SURVIVED',flush=True)
            if not result: failures.append(key)
    (base/file).write_text(''.join(code))
print(len(seen),'tested,',len(failures),'survivors')
sys.exit(bool(failures))
