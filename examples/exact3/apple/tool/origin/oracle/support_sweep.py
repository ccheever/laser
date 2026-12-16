"""Fault receipts for the separate, offline test projections."""
from pathlib import Path
import os, re, shutil, subprocess, json
from survey import sha, save, data, stage, command
from verification import audit_mutations
from replay import replay

faults={
    'journey':('(cold.labels&3)!=1','(cold.labels&3)!=0'),
    'map_rule':('exact_origin_links_requests','exact_origin_link_request'),
    'bundle_equal':('actual==expected','actual!=expected'),
    'unit_map':('units!=1','units==1'),
    'no_account':('it took the account-origin archive','it took a different archive'),
}
def verify(root,work,env,pin,src):
    record=root/'support-faults.json'
    old=data(record)['results'] if record.exists() else {}
    helpers={name+'.lsrk':(root/'oracle'/(name+'.lsrk')).read_text() for name in ('journey','maps','units')}
    stripped={n:re.sub('^from .*$', '',s,flags=re.M) for n,s in helpers.items()}
    base=src.replace('from "types.lsrk" import ', 'from "types.lsrk" import AtSpan, ',1)
    body=base+'\n'+'\n'.join(stripped.values())
    rows=data(root/'oracle/observations.json')
    alltests=replay(rows,body)
    results={}
    for file,text in helpers.items():
        entries=re.findall(r'^pub fn at_origin_(\w+)\(',text,re.M)
        tests=replay([r for r in rows if r[0] in entries],body)
        pieces={'types':(work/'types.lsrk').read_text(),'fixed':tests,'source':text,'joined':base,
                'driver':Path(__file__).read_text(),'runner':(root/'oracle/trial.py').read_text(),
                'wasm':(root/'oracle/wasm.js').read_text()}
        if file=='units.lsrk':pieces['symbols']=helpers['maps.lsrk']
        hashes={k:sha(v) for k,v in pieces.items()}
        if old.get(file,{}).get('manifest')==hashes and old[file]['pin']==pin:
            results[file]=old[file]
            continue
        folder=work/('support-'+file)
        folder.mkdir(exist_ok=True)
        for name,value in [('name',file),('fixed',tests),('all',alltests),(file,text),
                           ('base',body.replace(stripped[file],'// MUTATION SLOT'))]:
            (folder/name).write_text(value)
        for name in ('trial.py','wasm.js'):shutil.copyfile(root/'oracle'/name,folder/name)
        shutil.copyfile(work/'types.lsrk',folder/'types.lsrk')
        dst=work/(file+'.tsv')
        dst.unlink(missing_ok=True)
        cmd=['kmutate',file,*command,'--out',str(dst)]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=folder,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(p.stdout[-700:],flush=True)
        assert dst.exists() and p.returncode in (0,1) and 'SURVIVED\t' not in dst.read_text(),file
        stage(folder,env,file)
        targets={}
        for op in entries:
            before,after=faults[op]
            assert text.count(before)==1
            (folder/file).write_text(text.replace(before,after))
            targets[op]=stage(folder,env,op,True)
        (folder/file).write_text(text)
        old[file]=results[file]=dict(manifest=hashes,pin=pin,command=' '.join(command),targets=targets,report=dst.read_text())
        save(record,dict(results=old))
    out=dict(identity=sha(json.dumps(results,sort_keys=True)),command='per file in support-faults.json',results=results)
    save(record,out)
    return dict(audit_mutations(out),targeted=sum(len(x['targets']) for x in results.values()))
