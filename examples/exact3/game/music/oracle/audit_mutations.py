from pathlib import Path
import os,sys,subprocess
d=Path(sys.argv[1])
source=(d/'boundaries.lsrk').read_text()
for i,line in enumerate(Path('oracle/audit_mutations.tsv').read_text().splitlines()):
    module,old,new,test=line.split('\t')
    assert old in Path(module).read_text() and source.count(old)==1
    p=d/f'audit_mutant{i}.lsrk'
    p.write_text(source.replace(old,new))
    result=subprocess.run([os.environ['LASER'],'test',p],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    p.with_suffix('.log').write_text(result.stdout)
    if not result.returncode or 'FAIL '+test not in result.stdout:sys.exit(f'Unexpected result for {module} {test}: {result.stdout[-400:]}')
    print('refused',module,test,flush=True)
