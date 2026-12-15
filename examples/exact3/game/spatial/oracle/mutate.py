from pathlib import Path
import os,subprocess,sys,re
root=Path(sys.argv[1])
source=Path(sys.argv[2]).read_text()
cases=Path('oracle/mutations.tsv').read_text().splitlines()
for i,line in enumerate(cases):
    file,before,after=line.split('\t')
    assert before in Path(file).read_text()
    assert before in source
    path=root/f'mutant{i}.lsrk'
    path.write_text(source.replace(before,after,1))
    run=subprocess.run([os.environ['LASER'],'test',path],capture_output=True,text=True)
    log=run.stdout+run.stderr
    (root/f'mutant{i}.log').write_text(log)
    if not run.returncode or not re.search(r'FAIL test_',log):
        raise SystemExit(f'{file} mutant {i} escaped or failed to compile\n'+log[-500:])
    print(file,i,re.search(r'FAIL test_\w+',log)[0],flush=True)
print(f'{len(cases)} runtime mutations rejected')
