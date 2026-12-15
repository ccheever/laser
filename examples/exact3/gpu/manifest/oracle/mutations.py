from pathlib import Path
import subprocess, os
S=Path(os.environ['S'])
work=S/'mutants'
work.mkdir(exist_ok=True)
original=(S/'gm.lsrk').read_text()
failed=[]
for i,line in enumerate(Path('oracle/mutations.tsv').read_text().splitlines()):
    name,old,new=line.split('\t')
    old,new=(v.replace('\\n','\n').replace('\\t','\t') for v in (old,new))
    assert old in original,name
    k=work/'mutant.lsrk'
    k.write_text(original.replace(old,new,1))
    with (work/(name+'.log')).open('wb') as log:
        subprocess.run([os.environ['LASER'],'build',k,'--dev','--target=native64','--lean','--static-lib',work/'libgm.a','--emit-abi',work/'abi'],stdout=log,stderr=subprocess.STDOUT,check=True)
        subprocess.run(['rustc','--edition','2024','oracle/compare.rs','-L',work,'-lstatic=gm','-o',work/'run'],check=True)
        r=subprocess.run([work/'run'],capture_output=True)
        log.write(r.stdout+r.stderr)
    killed=r.returncode!=0 and b'mismatch #' in r.stderr
    if name=='a-vk-name-nul':
        with k.open('a') as f: f.write('\n'+Path('tests.lsrk').read_text())
        r=subprocess.run([os.environ['LASER'],'test',k],capture_output=True)
        (work/'map-test.log').write_bytes(r.stdout+r.stderr)
        killed=r.returncode!=0 and b'FAIL test_gm_map_nul' in r.stdout+r.stderr
    print(name,'refused' if killed else 'survived',flush=True)
    if not killed:failed.append(name)
assert not failed,failed
