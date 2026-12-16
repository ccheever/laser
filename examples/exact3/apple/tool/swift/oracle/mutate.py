from pathlib import Path
import fcntl, hashlib, json, os, shutil, subprocess, re
from check import source, work, test_source, laser
from replay import survey,edges
from fast import project

def tests():
    return test_source().replace('test_name_', 'test_at_name_')+'\n'+survey()+'\n'+edges()+'\n'+Path('oracle/boundaries.lsrk').read_text()+'\n'+Path('oracle/refusals.lsrk').read_text()

def identity(src,cases):
    h=hashlib.sha256()
    for data in (src,cases,Path('../types.lsrk').read_text(),Path('../oracle/wasm.js').read_text(),
                 Path('oracle/fault.py').read_text(),Path('oracle/fast.py').read_text(),Path(__file__).read_text(),subprocess.check_output([laser,'--version'],text=True)):
        h.update(data.encode())
    return h.hexdigest()

def sweep(src,cases):
    with (work/'mutation.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        return locked_sweep(src,cases)

def locked_sweep(src,cases):
    stage=work/'faults'
    stage.mkdir(exist_ok=True)
    digest=identity(src,cases)
    cache=work/'mutations.json'
    saved=json.loads(cache.read_text()) if cache.exists() else {}
    if saved.get('sha256')!=digest: saved={'sha256':digest,'files':{}}
    files=saved['files']
    for name in reversed(Path('order').read_text().splitlines()):
        if name.startswith('vendor/') or name in files: continue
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
            'launch':'launch|session|publication',
            'row_raster':'raster','headers':'header|publication'}
        pattern=groups.get(Path(name).stem,'emit|host|list|image|configuration|fields')
        if name in ('selection.lsrk','sdui.lsrk'): pattern+='|guard'
        if name in ('hooks.lsrk','features.lsrk','host.lsrk','composite.lsrk','acceptance.lsrk'):
            pattern+='|bad_provider|first_refusal|one_suite|field_and_wake'
        selected=[t for t in cases.split('@export_abi') if re.search('pub fn test_at_('+pattern+')',t)]
        vectors=''.join('@export_abi'+t for t in selected)
        # Preserve the mutation target verbatim. Prune only unrelated sibling code.
        if name in ('row_raster.lsrk','catalogue.lsrk','headers.lsrk','launch.lsrk','archives.lsrk'):
            marker='// FAULT FILE\n'
            projected=project(before+marker+after,vectors+'\n'+item)
            # A pruned predecessor can own the marker. Place the file last in this case.
            if marker in projected: before,after=projected.split(marker)
            else: before,after=projected+'\n','\n'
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
        files[name]=dict(command=' '.join(command).replace(str(d),'DIR').replace(str(stage),'WORK'),exit=p.returncode,report=table.read_text().splitlines())
        cache.write_text(json.dumps(saved,indent=2)+'\n')
    return saved

if __name__=='__main__': sweep(source(),tests())
