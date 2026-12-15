"""Mutation audit over an isolated copy of the real K sources and replay."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import shlex

def audit(w,code,replay):
    root=w/'audit'
    root.mkdir(exist_ok=True)
    files=Path('sources.txt').read_text().splitlines()
    own='\n'.join(Path(f).read_text() for f in files)
    assert code.endswith(own)
    for f in files:
        shutil.copyfile(f,root/f)
    (root/'prelude.lsrk').write_text(code[:-len(own)])
    (root/'suite.lsrk').write_text(replay)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+='cat prelude.lsrk '+' '.join(files)+' suite.lsrk > mutated.lsrk && exec "$LASER" test mutated.lsrk > "$CLI_MUTATION_LOG" 2>&1'
    # Capture the actual test refusal. If kmutate breaks a token (e.g.
    # '..<' in a range), keep that finding and try another seed too.
    for f in sorted(files, key=lambda x: x not in ('texts.lsrk','api.lsrk')):
        for seed in range(1,5):
            name=f if seed==1 else f+'_'+str(seed)
            path=w/(name+'.tsv')
            path.unlink(missing_ok=True)
            log=w/(name+'.test.log')
            log.unlink(missing_ok=True)
            args=['kmutate',f,'--root','.','--run',cmd,'--max','1','--seed',str(seed),'--timeout','240','--out',str(path)]
            print(name,flush=True)
            env=dict(os.environ,CLI_MUTATION_LOG=str(log))
            p=subprocess.run(args,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (w/(name+'.log')).write_bytes(p.stdout)
            results=list(csv.DictReader(path.open(),delimiter='\t')) if path.exists() else []
            out=log.read_text(errors='replace') if log.exists() else ''
            failed=[line.split(':',1)[0].strip() for line in out.splitlines() if 'FAIL test_cli_' in line]
            syntax_only=bool(results and results[0]['result']=='refused' and not failed)
            entry=dict(name='audit_'+name,command=shlex.join(args).replace(str(w),'$WORK'),
                       cwd='$WORK/audit',exit=p.returncode,results=results,failed_tests=failed)
            if not failed:
                entry['log']=(out or p.stdout.decode(errors='replace'))[-400:].replace(str(w),'$WORK')
            if syntax_only and seed==4:
                raise RuntimeError('No test detected the mutations in '+f)
            yield entry
            if not syntax_only:
                break

if __name__=='__main__':
    import check
    code,replay=check.stage()
    with (check.w/'audit.jsonl').open('w') as stream:
        for record in audit(check.w,code,replay):
            print(record['results'],record.get('log', ''),flush=True)
            print(json.dumps(record),file=stream,flush=True)
