"""Re-run every surviving spelling, including both operators on ambiguous lines."""
import csv,json,os,re,shutil,subprocess,sys,tempfile
from pathlib import Path

def rows(file):
    with file.open() as f: return list(csv.DictReader(f,delimiter='\t'))

def run(root):
    return subprocess.run([sys.executable,'-B','oracle/mutant.py'],cwd=root,capture_output=True,text=True)

def recheck(root,paths):
    p=run(root)
    if p.returncode: raise RuntimeError(p.stderr[-2000:])
    report=[]
    seen=set()
    for path in paths:
        for row in rows(path):
            if row['result']!='SURVIVED': continue
            src=Path(row['file'])
            line=int(row['line'])-1
            lines=src.read_text().splitlines(keepends=True)
            original=lines[line]
            if original.strip()!=row['source']:
                matches=[i for i,s in enumerate(lines) if s.strip()==row['source']]
                assert len(matches)==1,(path,line)
                line=matches[0]
                original=lines[line]
            old,new=row['was'],row['became']
            if new=='(removed)': new=''
            pattern=re.escape(old)
            if old in ('or','and','not'): pattern=r'\b'+pattern+r'\b'
            locations=list(re.finditer(pattern,original))
            assert locations,row
            for hit in locations:
                key=(src,line,hit.start(),old,new)
                if key in seen: continue
                seen.add(key)
                lines[line]=original[:hit.start()]+new+original[hit.end():]
                (root/src).write_text(''.join(lines))
                p=run(root)
                verdict='SURVIVED' if not p.returncode else 'refused'
                print(src,line+1,hit.start(),old,'->',new,verdict,flush=True)
                report.append(dict(file=str(src),line=line+1,column=hit.start()+1,was=old,became=row['became'],result=verdict))
                shutil.copyfile(src,root/src)
    return report

if __name__=='__main__':
    os.environ['WEB_BINDINGS_TYPES']=str(Path('../types.lsrk').resolve())
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        root=Path(tmp)/'bindings'
        shutil.copytree('.',root)
        shutil.copyfile('../types.lsrk',root.parent/'types.lsrk')
        result=recheck(root,sorted(Path('oracle/audits').glob('*.tsv')))
        Path('oracle/recheck.json').write_text(json.dumps(result,indent=2)+'\n')
        def key(r): return (r['file'],int(r['line']),r['was'],r['became'])
        allowed={key(r) for r in rows(Path('mutation-survivors.tsv'))}
        found={key(r) for r in result if r['result']=='SURVIVED'}
        if found-allowed: raise RuntimeError(f'unexplained survivors: {found-allowed}')
