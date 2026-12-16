"""Build record graphs from the same sources in the library and the fault checks."""
from pathlib import Path
import re,shutil,tempfile

graphs={'leases': ([], ['EaCapabilityInfo','ai_live','ai_erase','ai_modules','ai_answer'], 'leases'),
        'carrier': ([], ['ai_retire'], 'carrier'),
        'errors': ([], [], 'errors'),
        'collections': (['rows','maps'], ['ai_edit'], 'rows'),
        'names': (['types'], ['ai_projection'], 'names')}

def lease_cases():
    return Path('oracle/lease_cases.lsrk').read_text()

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
            src='vendor/apple/' if module=='types' else 'state/'
            shutil.copyfile(src+module+'.lsrk',work/(module+'.lsrk'))
        for line in Path('state/'+name+'.lsrk').read_text().splitlines():
            (imports if line.startswith('from ') else declarations).append(line)
        if body is None:
            context=''.join(Path(n).read_text()+'\n' for n in Path('order').read_text().splitlines())
            for dep in deps:
                declarations.append(re.search(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) '+dep+r'\b.*\n(?:\t.*\n)*',context,re.M)[0])
    if only=='leases': declarations.append(lease_cases())
    return '\n'.join(imports+declarations+[body or ''])

def replay(name,root,laser,run):
    key=graph(name)
    with tempfile.TemporaryDirectory(dir=root) as d:
        path=Path(d)/'fault.lsrk'
        path.write_text(stage(Path(d),only=key))
        module=path.with_suffix('.wasm')
        run(laser,'build',path,'--lean','--dev','--target=wasm32','-o',module)
        if key=='leases':
            assert int(run('node','oracle/wasm.js',module).split()[0])==lease_cases().count('pub fn test_')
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
    run('rustc','--edition=2021','-O','oracle/zeros.rs','-o',root/'zeros')
    zero_bits=run(root/'zeros')
    (root/'zeros.tsv').write_text(zero_bits)
    shutil.copyfile('oracle/tables.rs',root/'tables.rs')
    run('rustc','--edition=2021','-O',root/'tables.rs','-L',root,'-lstatic=inputs','-o',root/'tables')
    ops,samples=map(int,run(root/'tables').split())
    assert ops>=100000 and samples>0
    return dict(table_rounds=ops,clock_samples=samples,deadlines=samples//2,
                zero_probe=[row.split() for row in zero_bits.splitlines()])

def projection(tree,root,run):
    from adapter.install import replace
    source=(tree/'apple/inputs/worker_mac.rs').read_text()
    a=source.index('#[derive(Default)]\nstruct IdentifierRows')
    b=source.index('impl Frame {',a)
    c=source.index('    #[cfg(test)]',b)
    method=source[b:c]+'}\n'
    (root/'stock_names.rs').write_text(source[a:b]+method)
    body=Path('oracle/adapter/worker_mac.inc').read_text().split('// @project_identifiers\n')[1].split('// @')[0]
    adapted=replace(method,'project_identifiers',body)
    (root/'mixed_names.rs').write_text(Path('oracle/adapter/names.rs').read_text()+adapted)
    shutil.copyfile('oracle/projection.rs',root/'projection.rs')
    run('rustc','--edition=2021','-O',root/'projection.rs','-L',root,'-lstatic=inputs','-o',root/'projection')
    frames=int(run(root/'projection'))
    assert frames>=100000
    return frames

def routes(tree,root,run):
    from adapter.install import replace
    source=(tree/'apple/inputs/worker_carrier.rs').read_text()
    method=source[source.index('impl WorkerSession {'):source.index('    pub(super) fn retry_replies')]+'}\n'
    (root/'stock_route.rs').write_text(method)
    body=Path('oracle/adapter/worker_carrier.inc').read_text().split('// @receive_requests\n')[1].split('// @')[0]
    (root/'mixed_route.rs').write_text(replace(method,'receive_requests',body))
    shutil.copyfile('oracle/routes.rs',root/'routes.rs')
    run('rustc','--edition=2021','-O','--cfg','exact_mac_modules','--cfg','exact_mac_calls',
        root/'routes.rs','-L',root,'-lstatic=inputs','-o',root/'routes')
    count=int(run(root/'routes'))
    assert count>=50000
    return count

def leases(tree,root,flags,libs,run):
    from adapter.install import install
    installed=install(tree,root)
    for label,directory in [('stock',tree/'apple/inputs'),('mixed',installed)]:
        source=(directory/'worker_modules.rs').read_text()
        a=source.index('#[derive(Default)]\npub(super) struct Projection')
        b=source.index('#[derive(Clone, Copy, Debug)]',a)
        defs=source[a:b]
        if label=='mixed': defs+=Path('oracle/adapter/stamps.rs').read_text()
        (root/(label+'_leases.rs')).write_text(defs)
    shutil.copyfile('oracle/leases.rs',root/'leases.rs')
    run('rustc','--edition=2021','-O',*flags,'--extern','exact_engine_api='+libs['exact_engine_api'],
        root/'leases.rs','-L',root,'-lstatic=inputs','-o',root/'leases')
    count=int(run(root/'leases'))
    assert count>=100000
    return count
