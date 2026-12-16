"""Relink the actual job with each surviving audit edit, after a passing control."""
from work import *
from faults import seeds

def reviewer():
    control=(OUT/'observe.lsrk').read_text()
    fixtures={'M3':'ancestry_epoch_vectors','M7':'sparse_budget_vectors','M12':'isolated_serial_vectors'}
    refused={}
    for name,old,new in seeds:
        key=name.split()[0]
        if key not in fixtures:continue
        case=fixtures[key]
        root=OUT/key
        root.mkdir(exist_ok=True)
        for module in ['pages.lsrk','bookmarks.lsrk']:shutil.copyfile(OUT/module,root/module)
        assert control.count(old)==1
        (root/'observe.lsrk').write_text(control.replace(old,new,1))
        run(LASER,'build','observe.lsrk','--target=native64','--release','--lean','--emit-abi',root,
            '--static-lib',root/'libobserve.a',cwd=root)
        lib=root/'libobserve_k.rlib'
        run('rustc','--edition=2024','--crate-type=rlib','--crate-name=observe_k','-Copt-level=3',
            root/'observe.rs',f'-Lnative={root}','-lstatic=observe','-o',lib)
        flags='\x1f'.join([f'-Ldependency={root}',f'--extern=observe_k={lib}'])
        (root/'rows.txt').write_text('')
        env=dict(os.environ,OBS_ROWS=str(root/'rows.txt'),CARGO_TARGET_DIR=str(root/'build'),
                 CARGO_ENCODED_RUSTFLAGS=flags)
        p=subprocess.run(['cargo','test','--offline','--locked','-p','exact-layout','--lib',case,
                          '--','--test-threads=1'],cwd=OUT/'integrated',env=env,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (root/'result.log').write_text(p.stdout)
        assert p.returncode and case+' ... FAILED' in p.stdout and 'assertion' in p.stdout,p.stdout[-1600:]
        refused[key]=case
        print('Integrated mutation refused',key,case,flush=True)
    assert refused==fixtures
    return refused
if __name__=='__main__':reviewer()
