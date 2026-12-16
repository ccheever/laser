"""Check the exact fixed-input projection before spending CPU on new faults."""
import hashlib, json, os, shutil, subprocess
from pathlib import Path

def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()

def sweep(work,native,modules):
    results={}
    out=work/'mutations'
    out.mkdir(exist_ok=True)
    for name,source,cases in modules:
        local=Path(name+'.lsrk')
        body=local.read_text()
        before,after=source.split(body)
        # Both stages read only this file, its joined providers and rendered
        # assertions. The fast stage runs a prefix before the complete replay.
        script='cat before '+local.name+' after > mutant.lsrk && "$LASER" test mutant.lsrk --json'
        fast=script.replace(' after >',' fast >')
        inputs={k:sha(s) for k,s in [('implementation',body),('joined',source),
                                    ('cases',cases),('command',script)]}
        committed=Path('oracle')/(name+'.json')
        saved=out/committed.name
        report=None
        for file in [committed,saved]:
            if not file.exists(): continue
            record=json.loads(file.read_text())
            if record.get('inputs')!=inputs or record.get('compiler_pin')!=os.environ['K_PIN']: continue
            if record['command'][-1]!=script: raise ValueError(name)
            if '--fast' in record['command']:
                if record['runner_sha256']!=sha(Path(__file__).read_text()): continue
                if record['command'][record['command'].index('--fast')+1]!=fast: continue
            report=record
            break
        if report is None:
            folder=work/('sweep-'+name)
            folder.mkdir(exist_ok=True)
            shutil.copyfile(local,folder/local)
            (folder/'before').write_text(before)
            (folder/'after').write_text(after+cases)
            # Keep shared test helpers and guards, sampling the replay evenly.
            import re
            prefix=re.sub(r'\n@export_abi\npub fn test_at_appearance_(\d+)\(\).*?(?=\n@export_abi|\Z)',
                          lambda m:m[0] if int(m[1])%3==0 else '',cases,flags=re.S)
            (folder/'fast').write_text(after+prefix)
            tsv=work/(name+'.tsv')
            tsv.unlink(missing_ok=True)
            args=['kmutate',local.name,'--root','.', '--max','40','--jobs','2','--out','../'+tsv.name,
                  '--fast',fast,'--run',script]
            r=subprocess.run(args,cwd=folder,env=native,text=True,capture_output=True)
            print(name,r.stdout[-800:],r.stderr[-800:],flush=True)
            if not tsv.exists(): raise RuntimeError(r.stderr)
            runner=sha(Path(__file__).read_text())
            digest=sha(json.dumps([os.environ['K_PIN'],inputs,runner,args],sort_keys=True))
            report=dict(digest=digest,command=args,exit=r.returncode,mutations=tsv.read_text().splitlines(),
                        compiler_pin=os.environ['K_PIN'],runner_sha256=runner,inputs=inputs)
            saved.write_text(json.dumps(report,indent=2)+'\n')
        results[name]=report
    return results
