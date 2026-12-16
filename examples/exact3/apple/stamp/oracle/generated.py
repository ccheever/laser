"""The original and adapted crate share the original Cargo dependencies."""
import json,subprocess
def compare(work,libs,deps,n=1_000_000):
    from reader_harness import sources
    sources(work)
    args=['rustc','--edition=2021','-Cstrip=debuginfo','-O','-Ldependency='+str(work),*deps,'--extern',f'ast={work}/libast.rlib']
    more=[]
    for name in 'rustix exact_core_link exact_scene exact_scene_images exact_session_host'.split():
        more.extend(['--extern',f'{name}={libs[name]}'])
    from bypass import rust_fallbacks
    faults=rust_fallbacks(work,args,more)
    adapted=work/'libadapted.rlib'
    subprocess.run([*args,*more,work/'overlay/apple/stamp/src/lib.rs','--crate-name','adapted','--crate-type=rlib','-o',adapted],check=True)
    subprocess.run([*args,'--extern',f'adapted={adapted}','oracle/generate.rs','-o',work/'generated'],check=True)
    # Each original build-script call prints Cargo dependency directives.
    output=subprocess.check_output([work/'generated',str(n)],text=True).splitlines()
    assert all(line.startswith('cargo:rerun-if-changed=') for line in output[:-1])
    report=json.loads(output[-1])
    assert report['build_panics']>0
    assert min(report['comparisons'].values())>=1_000_000
    return dict(command=f'rustc -O oracle/generate.rs && generated {n}',stock_entries=len(faults),rust_fallbacks=faults,**report)
