from pathlib import Path
import os
import resource
import shutil
import statistics
import sys


def bench(run,dest):
    tree = Path(os.environ['RUST_TREE'])
    lib = (tree/'session/src/lib.rs').read_text()
    (dest/'digest.rs').write_text(lib[lib.index('pub(crate) fn digest'):lib.index('pub enum Started')])
    shutil.copyfile(tree/'session/tests/fixtures/origin-notes/app.contract',dest/'fixture.txt')
    shutil.copyfile('oracle/bench.rs',dest/'bench.rs')
    run('rustc','--edition=2021','-Copt-level=3','bench.rs','-Lnative=.',
        '-lstatic=session','-o','timing',cwd=dest)
    # Measure this process alone in a fresh parent. Previous children include rustc.
    p = run(sys.executable,'-c','''import resource,subprocess
subprocess.run(["./timing"],check=True)
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
''',cwd=dest)
    print(p.stdout)
    *rows, peak = p.stdout.splitlines()
    raw = [list(map(int,r.split())) for r in rows]
    assert len(raw)>1 and len({tuple(r[:3]) for r in raw})==1
    return dict(workload='FNV continuation over origin-notes/app.contract',
                columns='bytes rounds digest rust_ns k_ns rust_repeat_ns',samples=raw,
                median_ns=[statistics.median(col) for col in list(zip(*raw))[3:]],
                combined_peak_bytes=int(peak)*(1 if sys.platform=='darwin' else 1024))
