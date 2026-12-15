"""Replay the pinned vectors in each single-fault copy."""
import csv,os,sys,subprocess,shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
if os.environ.get('KMUTATE_ROOT'):
    import re
    root=Path(os.environ['MUTATION_STAGE'])
    unit='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    unit=re.sub(r'(?m)^from .* import .*\n','',unit)
    test=Path('fault.lsrk')
    test.write_text(unit+(root/'tests.inc').read_text())
    sys.exit(subprocess.run([os.environ['LASER'],'test',test,'--pilot-fuel','200000000','--json']).returncode)

def audit(source,cases,limit):
    root=work/'audit'
    root.mkdir(exist_ok=True)
    os.environ['MUTATION_STAGE']=str(root)
    sanitizer=source[source.index('\nfn web_sanitize_append'):]
    (root/'tests.inc').write_text(sanitizer+'\n'+cases)
    data={}
    for path in map(Path,Path('order').read_text().splitlines()):
        if path.parts[0]=='vendor' or 'fn ' not in path.read_text(): continue
        result=root/(path.stem+'.tsv')
        args=['kmutate',str(path),'--root','.','--seed','1','--max',str(limit),'--out',str(result),
              '--run','python3 -B oracle/mutants.py']
        print(' '.join(args),flush=True)
        rc=subprocess.run(args).returncode
        if not result.exists(): raise RuntimeError((args,rc))
        data[path.name]=result.read_text()
    return data
