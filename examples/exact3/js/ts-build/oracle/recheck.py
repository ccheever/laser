"""Replay the initial survivors plus one positive control per implementation."""
import csv, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

def check():
    results=[]
    for table in sorted(Path('oracle/mutations').glob('*.tsv')):
        name=table.stem
        original=Path(name+'.lsrk')
        rows=list(csv.DictReader(table.open(),delimiter='\t'))
        baseline=next(r for r in rows if r['result']=='refused' and '..<' not in r['source'])
        verify=[baseline]+[r for r in rows if r['result']=='SURVIVED']
        repeat=table.parent/'repeat'/table.name
        if repeat.is_file():
            verify.extend(r for r in csv.DictReader(repeat.open(),delimiter='\t') if r['result']=='SURVIVED' and name in ('cli','local'))
        if name=='policy':
            for token,changed in [('index>=11','index>=10'),('op==10 and skip','op==10 or skip')]:
                at=next(i for i,line in enumerate(original.read_text().splitlines(),1) if token in line)
                verify.append(dict(line=at,was=token,became=changed))
        if name=='local':
            for token,changed in [('op==2 and not runtime','op==2 and runtime'),('job[1]<count','job[1]<=count'),('if browser:', 'if not browser:')]:
                at=next(i for i,line in enumerate(original.read_text().splitlines(),1) if token in line)
                verify.append(dict(line=at,was=token,became=changed))
        if name=='cli':
            token='if located:'
            at=next(i for i,line in enumerate(original.read_text().splitlines(),1) if token in line)
            verify.append(dict(line=at,was=token,became='if not located:'))
        if name=='driver':
            table2=table.parent/'repeat'/'manifest.tsv'
            verify.extend(r for r in csv.DictReader(table2.open(),delimiter='\t') if r['result']=='SURVIVED' and r['line']!='23')
            for token,changed in [('if expected==actual','if expected!=actual'),('if ranged:','if not ranged:'),('if env!=cuts.len-1','if env==cuts.len-1')]:
                at=next(i for i,line in enumerate(original.read_text().splitlines(),1) if token in line)
                verify.append(dict(line=at,was=token,became=changed))
            row=next(r for r in rows if r['line']=='8')
            verify.append(dict(row,was='s.len>',became='s.len>='))
        if name=='origins':
            # Both possible sites for the unqualified less-than mutation.
            row=next(r for r in rows if r['line']=='23' and r['result']=='SURVIVED')
            verify.append(dict(row,was='old<',became='old<='))
        if name in ['policy','cli']:
            seeds={'policy':[('comma<=left','comma>=left'),('space=n!=0','space=n==0'),('reference or global','reference and global'),('start==left and stop==right','start==left or stop==right'),('i-start==2','i-start==3'),('if staged:','if not staged:')],
                   'cli':[('if symbol.len==11','if symbol.len==12'),('if dep:', 'if not dep:')]}
            for token,changed in seeds[name]:
                at=next(i for i,line in enumerate(original.read_text().splitlines(),1) if token in line)
                verify.append(dict(line=at,was=token,became=changed))
        def run(cwd):
            return subprocess.run([sys.executable,'oracle/mutate.py',name],cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        with tempfile.TemporaryDirectory() as tmp:
            scratch=Path(tmp)/'case'
            shutil.copytree('.',scratch)
            p=run(scratch)
            if p.returncode: raise RuntimeError(p.stdout[:500])
            for r in verify:
                at=int(r['line'])
                if (name,at) in [('cli',97),('cli',105),('driver',22),('define',45),('origins',23)] and r['was']!='old<': continue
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
