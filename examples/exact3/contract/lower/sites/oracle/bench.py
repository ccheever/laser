from pathlib import Path
import os, resource, subprocess, sys

def measure(run, work, oracle):
    reference = (Path(os.environ['RUST_TREE'])/'contract/lower/src/sites.rs').read_text()
    start = reference.index('    pub(crate) fn check_regions(')
    end = reference.index('\n    }',start)+6
    (work/'check_regions.rs').write_text('impl Sites {\n'+reference[start:end]+'\n}')
    (work/'bench.rs').write_text((oracle/'bench.rs').read_text())
    run('bench_ffi','rustc','--crate-name','cl_ffi','--crate-type=rlib','--edition=2024',
        '-O','abi/sites.rs','-L','.','-l','static=sites')
    run('bench_build','rustc','--edition=2024','bench.rs','-O','-L','.',
        '--extern','cl_ffi=libcl_ffi.rlib')
    print(run('bench',sys.executable,'-B',oracle/'bench.py'))

if __name__=='__main__':
    # This interpreter has only the benchmark child, never the compiler.
    subprocess.run(['./bench'],check=True)
    rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    print('peak_rss_kib='+str(rss//1024 if sys.platform=='darwin' else rss))
