from pathlib import Path
import fcntl, hashlib, json, os, shutil, subprocess, re
from check import source, work, test_source, laser
from replay import survey,edges


def tests():
    return test_source().replace('test_name_', 'test_at_name_')+'\n'+survey()+'\n'+edges()+'\n'+Path('oracle/boundaries.lsrk').read_text()+'\n'+Path('oracle/refusals.lsrk').read_text()

def pin():
    return subprocess.check_output([laser,'--version'],text=True).strip()

def identity(src,cases):
    return hashlib.sha256((src+cases).encode()).hexdigest()

def inputs(item,vectors):
    h=hashlib.sha256()
    for data in (item.strip(),vectors.strip(),Path('oracle/fault.py').read_text(),Path('../oracle/wasm.js').read_text()):
        h.update(data.encode())
    return h.hexdigest()

def sweep(src,cases,force=False):
    with (work/'mutation.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        return locked_sweep(src,cases,force)

def locked_sweep(src,cases,force):
    stage=work/'faults'
    stage.mkdir(exist_ok=True)
    digest=identity(src,cases)
    cache=work/'mutations.json'
    saved={'sha256':digest,'files':{}}
    files=saved['files']
    previous={}
    if not force:
        for record in (Path('oracle/mutations.json'),cache):
            if record.exists(): previous.update(json.loads(record.read_text())['files'])
    compiler=pin()
    for name in reversed(Path('order').read_text().splitlines()):
        if name.startswith('vendor/'): continue
        item=re.sub(r'^from .*$', '', Path(name).read_text(),flags=re.M).strip()
        before,after=src.split(item)
        d=stage/Path(name).stem
        d.mkdir(exist_ok=True)
        for f in ('../types.lsrk','oracle/fault.py','../oracle/wasm.js',name):
            shutil.copyfile(f,d/Path(f).name)
        (d/name).write_text(item+'\n')
        # Restrict the cheap stage to each file's own fixed vectors.
        groups={'selection':'worker|option|env|bridge|attach|requests|reply',
            'sdui':'attach|reply|core|exit|command|publication',
            'archives':'args|reply|command|bridge|attach|publication',
            'catalogue':'name|header|args|session|publication',
            'launch':'launch|session|list|publication',
            'row_raster':'raster|list','headers':'header|emit'}
        pattern=groups.get(Path(name).stem,'emit|host|list|image|configuration|fields')
        pattern+='|guard|publication'
        if name in ('hooks.lsrk','features.lsrk','host.lsrk','composite.lsrk'):
            pattern+='|bad_provider|first_refusal|one_suite|field_and_wake'
        selected=[t for t in cases.split('@export_abi') if re.search('pub fn test_at_('+pattern+')',t)]
        vectors=''.join('@export_abi'+t for t in selected)
        key=inputs(item,vectors)
        entry=previous.get(name,{})
        if entry.get('inputs')==key:
            files[name]=entry
            continue
        (d/'before.txt').write_text(before)
        (d/'after.txt').write_text(after)
        (d/'cases.txt').write_text(vectors)
        table=stage/(name+'.tsv')
        table.unlink(missing_ok=True)
        command=['kmutate',str(d/name),'--root',str(d),'--max','10','--jobs','2','--seed','31','--run','python3 -B fault.py '+name,'--out',str(table)]
        print(' '.join(command),flush=True)
        p=subprocess.run(command,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (stage/(name+'.log')).write_text(p.stdout)
        print(p.returncode,p.stdout[-400:],flush=True)
        if not table.exists() or p.returncode not in (0,1):raise RuntimeError(name)
        statuses=[row.split('\t')[5] for row in table.read_text().splitlines()[1:]]
        if not statuses or set(statuses)-{'SURVIVED','refused'}:raise RuntimeError(statuses)
        files[name]=dict(inputs=key,compiler=compiler,graph=hashlib.sha256(src.encode()).hexdigest(),command=' '.join(command).replace(str(d),'DIR').replace(str(stage),'WORK'),exit=p.returncode,report=table.read_text().splitlines())
        cache.write_text(json.dumps(saved,indent=2)+'\n')
    return saved

if __name__=='__main__': sweep(source(),tests())
