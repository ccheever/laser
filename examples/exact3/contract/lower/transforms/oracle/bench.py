from check import *

def bench():
    (work/'transforms.lsrk').write_text(joined())
    run([laser,'build','transforms.lsrk','--release','--lean','--static-lib','libtransforms.a','--emit-abi','abi'],'bench_build')
    run(['cargo','build','--offline','--locked','--release','-p','contract-lower'],'bench_rust',tree)
    deps=Path(env['CARGO_TARGET_DIR'])/'release'
    run(['rustc','--crate-name','ffi','--crate-type=rlib','-O','abi/transforms.rs','--edition=2024',
         '-L','.','-l','static=transforms'],'bench_abi')
    run(['rustc','--edition=2024','-O','-Cpanic=abort',*[x for d in sorted(deps.glob('build/*/*/out')) for x in ('-L',f'dependency={d}')],
         '--extern',f'contract_lower={deps}/libcontract_lower.rlib','--extern','ffi=libffi.rlib',
         oracle/'bench.rs','-o','bench'],'bench_link')
    print(run(['/usr/bin/time','-f','peak_rss_kib=%M','./bench'],'bench'),end='')

if __name__=='__main__':
    bench()
