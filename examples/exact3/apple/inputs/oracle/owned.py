"""Build record graphs from the same sources in the library and the fault checks."""
from pathlib import Path
import re,shutil,tempfile

graphs={'collections': (['rows','maps'], ['ai_edit'], 'rows')}

def members():
    return ['state/'+name+'.lsrk' for name,(files,_,_) in graphs.items() for name in [*files[1:],name]]

def graph(name):
    return next(k for k,(files,_,_) in graphs.items() if Path(name).stem in [k,*files])

def stage(work,body=None,only=None):
    imports=[]
    declarations=[]
    for name,(files,deps,_) in graphs.items():
        if only and name!=only: continue
        for module in files:
            shutil.copyfile('state/'+module+'.lsrk',work/(module+'.lsrk'))
        for line in Path('state/'+name+'.lsrk').read_text().splitlines():
            (imports if line.startswith('from ') else declarations).append(line)
        if body is None:
            context=''.join(Path(n).read_text()+'\n' for n in Path('order').read_text().splitlines())
            for dep in deps:
                declarations.append(re.search(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const) '+dep+r'\b.*\n(?:\t.*\n)*',context,re.M)[0])
    return '\n'.join(imports+declarations+[body or ''])

def replay(name,root,laser,run):
    key=graph(name)
    with tempfile.TemporaryDirectory(dir=root) as d:
        path=Path(d)/'fault.lsrk'
        path.write_text(stage(Path(d),only=key))
        module=path.with_suffix('.wasm')
        run(laser,'build',path,'--lean','--dev','--target=wasm32','-o',module)
        return vectors(key,module,run)

def vectors(key,module,run):
    count=int(run('node','oracle/'+graphs[key][2]+'.js',module).split()[0])
    assert count>0
    return count

def native(tree,root,run):
    worker=(tree/'apple/inputs/worker.rs').read_text()
    start=worker.index('struct SharedClock')
    end=worker.index('\n}',worker.index('impl SharedClock',start))+2
    (root/'clock.rs').write_text(worker[start:end])
    shutil.copyfile('oracle/adapter/tables.rs',root/'tables_adapter.rs')
    shutil.copyfile('oracle/tables.rs',root/'tables.rs')
    run('rustc','--edition=2021','-O',root/'tables.rs','-L',root,'-lstatic=inputs','-o',root/'tables')
    ops,samples=map(int,run(root/'tables').split())
    assert ops>=100000 and samples>0
    return dict(table_rounds=ops,clock_samples=samples,deadlines=samples//2)
