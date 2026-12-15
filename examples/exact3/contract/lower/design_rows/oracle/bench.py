import resource, shutil, subprocess
def bench(run,tree,target,work,here):
    run('cargo','build','--offline','--locked','--release','-p','contract-lower','-p','contract-syntax',cwd=tree)
    run('rustc','--crate-name','cl_ffi','--edition=2024','--crate-type=rlib','abi/rows.rs','-O','-L','.','-l','static=rows')
    args=[]
    release=target/'release'
    for d in [release/'deps',*release.glob('build/*/*/out')]:
        if d.is_dir(): args+=['-L',f'dependency={d}']
    for lib in ['contract_lower','contract_syntax']:
        args+=['--extern',f'{lib}={release}/lib{lib}.rlib']
    shutil.copyfile(here/'bench.rs',work/'bench.rs')
    run('rustc','--edition=2024','-O','-C','panic=abort','bench.rs','--extern','cl_ffi=libcl_ffi.rlib',*args)
    p=subprocess.Popen(['./bench'],cwd=work)
    pid,status,usage=__import__('os').wait4(p.pid,0)
    assert status==0
    p.returncode=0
    print('peak RSS (getrusage units)',usage.ru_maxrss)
