from pathlib import Path
import os, subprocess
s=Path(os.environ['S'])
text=(s/'schema.lsrk').read_text()
start=text.index('@export_abi\nfn test_sc_vector_')
body=text[:start]
vectors=[x.split('\t') for x in (s/'vectors.tsv').read_text().splitlines()]
results=[]
def mutate(i,group,old,new):
    assert body.count(old)==1,(old,body.count(old))
    cases=[v for name,v in vectors if name==group]
    if not cases:
        assert 'fn test_sc_'+group+'() -> bool:' in body,group
        cases=['test_sc_'+group+'()']
    src=body.replace(old,new)+'\n@export_abi\nfn test_sc_mutation() -> bool:\n\tfacets fuel\n'
    src+=''.join(f'\tif not ({v}): return false\n' for v in cases)+'\treturn true\n'
    path=s/'mutant.lsrk'
    path.write_text(src)
    p=subprocess.run([os.environ['LASER'],'test',path,'--target=native64'],capture_output=True,text=True)
    log=p.stdout+p.stderr
    (s/f'mutant-{i}.log').write_text(log)
    return p.returncode,log

for i,line in enumerate(Path('oracle/mutations.tsv').read_text().splitlines()):
    group,old,new=line.split('\t')
    code,log=mutate(i,group,old,new)
    failed=code!=0 and 'FAIL test_sc_mutation: pilot=Ok(0) arm1=\x60test_sc_mutation 0 0\x60 arm2=\x60test_sc_mutation 0 0\x60' in log
    if not failed: print(log[:600])
    print('mutant',i,group,'refused' if failed else 'NOT REFUSED',flush=True)
    results.append(failed)
assert all(results)

# This exact audit edit changes the execution status. Never count it as
# one of the ordinary wrong-answer refusals above.
code,log=mutate('checked','hash','*%0x517cc1b727220a95','*0x517cc1b727220a95')
assert code!=0 and 'FAIL test_sc_mutation: pilot=Err("Trap(Overflow' in log and 'arm1=`test_sc_mutation 2 0` arm2=`test_sc_mutation 2 0`' in log,log[:600]
print('checked hash overflow observed in all three arms')

# The reviewer's lower axis bound and mismatched array edits both trap.
# Keep them distinct from wrong answers, with the exact expected trap class.
for group,old,new,trap,status in [
    ('axis_letter','if c<120 or c>122','if c<119 or c>122','Overflow',2),
    ('child_lengths','if flags.len!=z.len','if flags.len<z.len','Bounds',1)
]:
    code,log=mutate(group,group,old,new)
    assert code!=0 and f'FAIL test_sc_mutation: pilot=Err("Trap({trap}' in log,log[:500]
    assert f'arm1=\x60test_sc_mutation {status} 0\x60 arm2=\x60test_sc_mutation {status} 0\x60' in log,log[:500]
    print('guard trap',group,trap)
