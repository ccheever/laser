"""Replay the initial survivors plus one positive control per implementation."""
import csv, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

def check():
    results=[]
    for table in sorted(Path('oracle/mutations').glob('*.tsv')):
        name=table.stem
        original=Path(name+'.lsrk')
        rows=list(csv.DictReader(table.open(),delimiter='\t'))
        baseline=next(r for r in rows if r['result']=='refused')
        verify=[baseline]+[r for r in rows if r['result']=='SURVIVED']
        if name=='driver':
            row=next(r for r in rows if r['line']=='8')
            verify.append(dict(row,was='s.len>',became='s.len>='))
        if name=='origins':
            # Both possible sites for the unqualified less-than mutation.
            row=next(r for r in rows if r['line']=='23' and r['result']=='SURVIVED')
            verify.append(dict(row,was='old<',became='old<='))
        def run(cwd):
            return subprocess.run([sys.executable,'oracle/mutate.py',name],cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        with tempfile.TemporaryDirectory() as tmp:
            scratch=Path(tmp)/'case'
            shutil.copytree('.',scratch)
            p=run(scratch)
            if p.returncode: raise RuntimeError(p.stdout[:500])
            for r in verify:
                at=int(r['line'])
                if (name,at) in [('driver',22),('define',45),('origins',23)] and r['was']!='old<': continue
                lines=original.read_text().splitlines(keepends=True)
                line=lines[at-1]
                assert r['was'] in line
                lines[at-1]=line.replace(r['was'],r['became'],1)
                (scratch/original).write_text(''.join(lines))
                p=run(scratch)
                if p.returncode==0: raise AssertionError(r)
                if 'Error: test_' not in p.stdout and 'RuntimeError:' not in p.stdout and 'trap' not in p.stdout:
                    raise RuntimeError((r,p.stdout[:600]))
                results.append(dict(file=original.name,line=at,change=[r['was'],r['became']],refused=True))
                print(results[-1],flush=True)
    return results
if __name__=='__main__':
    Path(os.environ['TMPDIR'],'recheck.json').write_text(json.dumps(check(),indent=2))
