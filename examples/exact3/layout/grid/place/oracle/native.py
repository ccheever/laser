def retirement(run,root,rust,work,abi,flags):
    lib=work/'libgd_place.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name=gd_place','--crate-type=rlib',
        abi/'place.rs','-Lnative='+str(abi),'-lstatic=place','-o',lib,cwd=rust)
    run('rustc',root/'oracle/retire.rs',*flags,'--extern=gd_place='+str(lib),'-o',work/'retire',cwd=rust)
    a,x,b,y=map(int,run(work/'retire').split())
    return dict(sparse_prefixes=a,dense_prefixes=b,sparse_max_drain=x,dense_max_drain=y)
