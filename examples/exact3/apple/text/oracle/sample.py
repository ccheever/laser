"""Replay fixed, file-specific vectors before spending time on native tests."""
from build import *
import csv, runpy

def scalar():
    sys.path.insert(0,str(root.parent/'oracle'))
    import group
    group.unit=runpy.run_path(str(root/'oracle/unit.py'))
    code=group.source()
    tests,_,_=group.cases((root/'oracle/vectors.txt').read_text(),code)
    return group.providers()+code+tests

def source(name):
    import mutate
    if name=='measure':return scalar()
    return mutate.mutation_source(name)

def sweep(name):
    import stamps
    folder=work/('sample_'+name)
    if folder.exists():shutil.rmtree(folder)
    folder.mkdir()
    path=(root if name=='measure' else root/'lib')/(name+'.lsrk')
    prefix,suffix=source(name).split(path.read_text())
    (folder/'before.inc').write_text(prefix)
    (folder/'after.inc').write_text(suffix)
    shutil.copyfile(path,folder/path.name)
    for f in ('types.lsrk','fields.lsrk'):shutil.copyfile(work/f,folder/f)
    shutil.copyfile(root.parent/'oracle/wasm.js',folder/'wasm.js')
    shutil.copyfile(root/'oracle/sample_run.py',folder/'replay.py')
    dest=work/(name+'.tsv')
    dest.unlink(missing_ok=True)
    cmd=['kmutate',path.name,'--root','.', '--fast','python3 -B replay.py '+name+' fast',
         '--run','python3 -B replay.py '+name,'--jobs','2','--max','40','--seed','1',
         '--timeout','900','--out',str(dest)]
    assert subprocess.run(cmd,cwd=folder).returncode in (0,1)
    rows=list(csv.DictReader(dest.open(),delimiter='\t'))
    assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
    outfile='mutations' if name=='measure' else name
    shutil.copyfile(dest,root/'oracle'/(outfile+'.tsv'))
    stamps.stamp(name)

if __name__=='__main__':
    stage()
    for name in sys.argv[1:]:sweep(name)
