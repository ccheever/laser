from check import *

# Use a fresh parent so RUSAGE_CHILDREN includes only the benchmark.
def measured():
    import resource
    subprocess.run(['./bench'],check=True)
    rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    print('peak_rss_kib=',rss//1024 if sys.platform=='darwin' else rss,sep='')

def bench():
    snapshots()
    (work/'transforms.lsrk').write_text(joined())
    run([laser,'build','transforms.lsrk','--release','--lean','--static-lib','libtransforms.a','--emit-abi','abi'],'bench_build')
    log=run(['cargo','build','--offline','--locked','--release','--message-format=json',
             '-p','contract-lower'],'bench_rust',tree)
    libs=[]
    for line in log.splitlines():
        if not line.startswith('{'): continue
        obj=json.loads(line)
        if obj.get('reason')=='compiler-artifact':
            # Proc macros also supply dynamic libraries on the host.
            libs.extend(Path(p) for p in obj['filenames'])
    lower,=[p for p in libs if p.name=='libcontract_lower.rlib']
    deps=sorted({p.parent for p in libs})
    run(['rustc','--crate-name','ffi','--crate-type=rlib','-O','abi/transforms.rs','--edition=2024',
         '-L','.','-l','static=transforms'],'bench_abi')
    run(['rustc','--edition=2024','-O','-Cpanic=abort',*[x for d in deps for x in ('-L',f'dependency={d}')],
         '--extern',f'contract_lower={lower}','--extern','ffi=libffi.rlib',
         oracle/'bench.rs','-o','bench'],'bench_link')
    print(run([sys.executable,'-B',Path(__file__).resolve(),'measure'],'bench'),end='')

if __name__=='__main__':
    if sys.argv[1:]==['measure']: measured()
    else: bench()
