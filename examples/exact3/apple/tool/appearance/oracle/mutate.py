"""Give kmutate only the relevant fixed-input replay and its dependencies."""
import hashlib, json, os, shutil, subprocess
from pathlib import Path

def sweep(work, native, modules):
    results={}
    for name, source, cases in modules:
        folder=work/('sweep-'+name)
        folder.mkdir(exist_ok=True)
        local=Path(name+'.lsrk')
        shutil.copyfile(local, folder/local)
        before, after=source.split(local.read_text())
        (folder/'before').write_text(before)
        (folder/'after').write_text(after+cases)
        script='cat before '+local.name+' after > mutant.lsrk && "$LASER" test mutant.lsrk --json'
        h=hashlib.sha256()
        for piece in [os.environ['K_PIN'],source,cases,script,Path(__file__).read_text()]:
            h.update(piece.encode())
        report=Path('oracle')/(name+'.json')
        old=json.loads(report.read_text()) if report.exists() else {}
        if old.get('digest')!=h.hexdigest():
            args=['kmutate',local.name,'--root','.', '--max','40','--jobs','2','--out','../'+name+'.tsv','--run',script]
            r=subprocess.run(args,cwd=folder,env=native,text=True,capture_output=True)
            print(r.stdout[-1000:],r.stderr[-500:],flush=True)
            tsv=(work/(name+'.tsv')).read_text()
            old=dict(digest=h.hexdigest(),command=args,exit=r.returncode,mutations=tsv.splitlines())
            report.write_text(json.dumps(old,indent=2)+'\n')
        results[name]=old
    return results
