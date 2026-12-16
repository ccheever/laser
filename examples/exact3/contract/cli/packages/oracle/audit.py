"""Rejoin one changed reader at a time and replay the K tests on wasm32."""
import csv, os, re, shutil, subprocess, sys
from pathlib import Path

def copy():
    module=sys.argv[2]
    files=sys.argv[3:]
    if files:
        Path(module+'.lsrk').write_text(Path('prelude').read_text()+'\n'.join(Path(f).read_text() for f in files))
    tests=module+'_test.lsrk'
    names=re.findall(r'^pub fn (test_cli_\w+)\(',Path(tests).read_text(),re.M)
    assert names
    args=[x for f in names for x in ('--wasm-export','laser_'+f)]
    subprocess.run([os.environ['LASER'],'build',tests,'--target=wasm32','--dev','--lean',
                    *args,'-o','sample.wasm'],check=True)
    subprocess.run(['node','wasm.js','sample.wasm',*names],check=True,timeout=10)

def sample(module,files,limit=8):
    from group_runner import run, work, repo, oracle, evidence, failures
    from audit_inputs import fingerprint,prior,reviewed,runner_hash
    root=work/('faults_'+module)
    root.mkdir(exist_ok=True)
    for p in (repo.parent/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(p,root/p.name)
    for f in ['shared.lsrk','workspace_policy.lsrk','json_types.lsrk','frames.lsrk',module+'_test.lsrk']:
        if (work/f).exists(): shutil.copyfile(work/f,root/f)
    shutil.copyfile(oracle/'audit.py',root/'audit.py')
    shutil.copyfile(repo.parent/'shared/oracle/wasm.js',root/'wasm.js')
    files=[f+'.lsrk' for f in files]
    for f in files: shutil.copyfile(repo/f,root/f)
    joined=(work/(module+'.lsrk')).read_text()
    own='\n'.join((repo/f).read_text() for f in files)
    assert joined.endswith(own)
    (root/'prelude').write_text(joined[:-len(own)])
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+='exec python3 -B audit.py copy '+module+' '+' '.join(files)
    for f in files:
        retained=prior(module,f,limit)
        if retained:
            evidence['rungs']['2'].append(retained)
            print('retained',f,retained['refused'],retained['seeded'],flush=True)
            continue
        path=work/(f+'.audit.tsv')
        path.unlink(missing_ok=True)
        args=['kmutate',f,'--root','.', '--max',str(limit),'--seed','1',
              '--timeout','150','--jobs','2','--out',path,'--run',cmd]
        log=run(2,'audit_'+f,args,cwd=root,exits=(0,1))
        count=re.search(r'(\d+) possible faults, trying (\d+)',log)
        assert count and int(count[2])==min(limit,int(count[1]))>0
        changes=list(csv.DictReader(path.open(),delimiter='\t'))
        assert len(changes)==int(count[2])
        bad=[r for r in changes if r['result']!='refused']
        entry=evidence['rungs']['2'][-1]
        entry.update(possible=int(count[1]),seeded=len(changes),refused=len(changes)-len(bad),survivors=bad)
        entry.update(runner_sha256=runner_hash(),compiler_pin=evidence['compiler_pin'],input_sha256=fingerprint(module,f,limit))
        if not reviewed(entry,f): failures.append('audit_'+f)

if __name__=='__main__': copy()
