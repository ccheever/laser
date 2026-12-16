"""Retain each unchanged file's original fault outcomes and compiler pin."""
from pathlib import Path
import hashlib, json, re, shutil, subprocess
from faults import changes

command=['--root','.', '--fast','python3 -B trial.py fast','--run','python3 -B trial.py full',
         '--max','4','--jobs','2','--timeout','600']
def sha(data):return hashlib.sha256(data.encode()).hexdigest()
def data(path):return json.loads(path.read_text())
def save(path,obj):path.write_text(json.dumps(obj,indent=2)+'\n')
def stage(folder,env,name,refuse=False):
    p=subprocess.run(['python3','-B','trial.py','fast'],cwd=folder,env=env,stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,text=True,timeout=600)
    if not refuse:
        assert p.returncode==0,p.stdout[-700:]
        return
    case=re.search(r'Error: laser_(test_origin_\w+)',p.stdout)
    assert p.returncode and case,(name,p.stdout[-600:])
    return case[1]

def sweep(root,work,src,tests,pin,env,refresh=False):
    paths=(root/'order').read_text().splitlines()
    local={p:(root/p).read_text() for p in paths if not p.startswith('vendor/')}
    common={p:sha((root/p).read_text()) for p in paths if p not in local}
    common.update({p:sha((root/'oracle'/p).read_text()) for p in ['trial.py','wasm.js','survey.py']})
    common['types']=sha((work/'types.lsrk').read_text())
    entries={('at_origin_'+k if not k.startswith('at_') else k):list(v) for k,v in changes.items()}
    names={p:set(re.findall(r'^pub fn (at_\w+)\(',text,re.M)) for p,text in local.items()}
    assert set(entries)==set.union(*names.values()),set(entries)^set.union(*names.values())
    record=root/'mutations.json'
    old=data(record)
    faults=data(root/'faults.json')
    chunks=re.split(r'(?=^pub fn test_origin_)',tests,flags=re.M)[1:]
    results={}
    refused={}
    for file,text in local.items():
        fixed='\n'.join(s.rstrip() for s in chunks if any(fn+'(' in s for fn in names[file]))
        # ROM-only files have no callable entries. Replay the consumers.
        if not fixed:
            symbols=re.findall(r'^(?:pub )?const (\w+)',text,re.M)
            uses=set.union(*(names[p] for p,t in local.items() if any(w in t for w in symbols)))
            fixed='\n'.join(s.rstrip() for s in chunks if any(fn+'(' in s for fn in uses))
        assert fixed,file
        manifest=dict(common,source=sha(text),cases=sha(fixed),
                      targets=sha(json.dumps({k:entries[k] for k in sorted(names[file])})))
        # Hash reachable cross-file declarations including constants.
        decls=dict(re.findall(r'^((?:pub )?(?:fn|const|record) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*)',src,re.M))
        needed=text+'\n'+fixed
        while True:
            words=set(re.findall(r'\b\w+\b',needed))
            extra=[d for d,k in decls.items() if k in words and d not in needed]
            if not extra:break
            needed+='\n'+'\n'.join(extra)
        manifest['reachable']=sha(needed)
        prev=old['results'].get(file,{})
        if not refresh and prev.get('manifest')==manifest and prev.get('pin')==pin:
            results[file]=prev
            for fn in names[file]:
                item=faults['refused'][fn]
                assert [item['before'],item['after']]==entries[fn] and item['test'] in fixed
                refused[fn]=item
            continue
        folder=work/('trial-'+file)
        folder.mkdir(exist_ok=True)
        original=re.sub(r'^from .*$','',text,flags=re.M)
        assert src.count(original)==1,file
        for key,value in [('name',file),('base',src.replace(original,'// MUTATION SLOT')),
                          ('fixed',fixed),('all',tests),(file,text)]:
            (folder/key).write_text(value)
        for p in ('trial.py','wasm.js'):shutil.copyfile(root/'oracle'/p,folder/p)
        shutil.copyfile(work/'types.lsrk',folder/'types.lsrk')
        dst=work/(file+'.tsv')
        dst.unlink(missing_ok=True)
        cmd=['kmutate',file,*command,'--out',str(dst)]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=folder,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(p.stdout[-700:],flush=True)
        assert dst.exists() and p.returncode in (0,1) and 'SURVIVED\t' not in dst.read_text(),file
        results[file]=dict(manifest=manifest,pin=pin,command=' '.join(command),
             log=p.stdout[-600:].replace(str(work),'$WORK'),report=dst.read_text())
        stage(folder,env,file)
        for fn in sorted(names[file]):
            before,after=entries[fn]
            start=text.index('pub fn '+fn+'(')
            assert before in text[start:].split('\n\n')[0],fn
            (folder/file).write_text(text[:start]+text[start:].replace(before,after,1))
            case=stage(folder,env,fn,True)
            print(fn,case,flush=True)
            refused[fn]=dict(before=before,after=after,test=case)
        (folder/file).write_text(text)
        # Retain completed files if a later sweep finds a survivor.
        old['results'][file]=results[file]
        faults['refused'].update(refused)
        save(record,old)
        save(root/'faults.json',faults)
    identity=sha(json.dumps(results,sort_keys=True))
    out=dict(identity=identity,pin=pin,command='per file, see mutations.json',results=results)
    save(record,out)
    save(root/'faults.json',dict(pin=pin,identity=identity,build='see per-file receipts',run='fixed vectors',refused=dict(sorted(refused.items()))))
    return out
