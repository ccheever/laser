"""Reapply the surviving kmutate edits in fresh copies after adding tests.

The kmutate TSV contains a line but no column. Check every matching edit
on that line if the token occurs more than once.
"""
import csv, hashlib, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

def variants(line,old,new):
    pattern=re.escape(old)
    if old.isalpha():pattern=r'\b'+pattern+r'\b'
    if old in '<>':pattern=r'(?<![<>-])'+pattern+r'(?![=<>])'
    if new=='(removed)':new=''
    if old=='not':pattern+=' '
    for match in re.finditer(pattern,line):
        if line[:match.start()].count('"')%2==0:
            yield line[:match.start()]+new+line[match.end():]

def run(directory,files):
    home=Path.cwd()
    os.environ['WEB_ROUTING_HOME']=str(home)
    with tempfile.TemporaryDirectory(dir=directory) as folder:
        w=Path(folder)/'recheck'
        shutil.copytree(home,w,ignore=shutil.ignore_patterns('.git','__pycache__'))
        env=dict(os.environ,KMUTATE_ROOT=str(w))
        def trial(extra):
            p=subprocess.run([sys.executable,'-B','oracle/mutate.py',*extra],cwd=w,env=env,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if not p.returncode:return 'SURVIVED'
            if 'AssertionError' in p.stdout or 'RuntimeError:' in p.stdout:return 'refused'
            if 'LSR0' in p.stdout or 'Lean certify gate failed' in p.stdout:return 'rejected'
            raise RuntimeError(p.stdout[-1300:])
        def attempt():
            first=trial(['fast'])
            return trial([]) if first=='SURVIVED' else first
        for key in files:
            src=home/(key+'.lsrk')
            env['ROUTING_FOCUS']=src.name
            assert attempt()=='SURVIVED','control failed'
            pin,digest=(directory/(key+'.pin')).read_text().split()
            assert pin==os.environ['K_PIN'] and hashlib.sha256(src.read_bytes()).hexdigest()==digest
            path=w/src.name
            lines=src.read_text().splitlines(keepends=True)
            rows=list(csv.DictReader((directory/(key+'.tsv')).open(),delimiter='\t'))
            with (directory/(key+'.again')).open('w') as out:
                for i,row in enumerate(rows):
                    if row['result']!='SURVIVED':continue
                    j=int(row['line'])-1
                    assert lines[j].strip()==row['source']
                    trials=list(variants(lines[j],row['was'],row['became']))
                    assert trials,row
                    results=[]
                    for text in trials:
                        path.write_text(''.join(lines[:j]+[text]+lines[j+1:]))
                        results.append(attempt())
                    path.write_text(''.join(lines))
                    print(i,*results,file=out,flush=True)
                    print(key,i,row['line'],row['was'],row['became'],results,flush=True)
if __name__=='__main__':
    run(Path(sys.argv[1]).resolve(),sys.argv[2:])
