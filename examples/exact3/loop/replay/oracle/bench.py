import shutil


def measure(stage,tree,run):
    source=(tree/'loop/src/hourly/timings.rs').read_text()
    part=source[source.index('#[derive(Clone, Copy)]'):source.index('    pub(crate) fn read(')]
    (stage/'resolve.rs').write_text(part+'}\n')
    shutil.copy('oracle/bench.rs',stage)
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=replay','-o','sample'],cwd=stage)
    print(run(['./sample'],cwd=stage),end='')
