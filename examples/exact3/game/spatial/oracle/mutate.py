from pathlib import Path
import os,subprocess,sys,re
root=Path(sys.argv[1])
source=Path(sys.argv[2]).read_text()
cases=Path('oracle/mutations.tsv').read_text().splitlines()
for i,line in enumerate(cases):
    file,before,after=line.split('\t')
    assert before in Path(file).read_text()
    # Select a complete captured test for this change. The clean full
    # suite runs separately. Every chosen test must fail at runtime.
    group=['box_0','roots_0','refuses_narrow_sum','answers_every0',
           'answers_every0','answers_every0','answers_every0','answers_every0',
           'candidates_candidates0','answers_every0','answers_every0','overlap',
           'overlap','overlap','box_0','digest','points','readings'][i]
    unit=source
    if file in ('digest.lsrk','examples.lsrk'):
        unit=(root/file).read_text()
    assert before in unit
    def choose(m):
        return m[0] if m[1]==group else ''
    unit=re.sub(r'^pub fn test_space_(\w+)\(\)[^\n]*\n(?:\t[^\n]*\n)+',choose,unit,flags=re.M)
    assert 'pub fn test_space_'+group+'()' in unit
    path=root/f'mutant{i}.lsrk'
    path.write_text(unit.replace(before,after,1))
    run=subprocess.run([os.environ['LASER'],'test',path],capture_output=True,text=True)
    log=run.stdout+run.stderr
    (root/f'mutant{i}.log').write_text(log)
    if not run.returncode or not re.search(r'FAIL test_',log):
        raise SystemExit(f'{file} mutant {i} escaped or failed to compile\n'+log[-500:])
    print(file,i,re.search(r'FAIL test_\w+',log)[0],flush=True)
print(f'{len(cases)} runtime mutations rejected')
