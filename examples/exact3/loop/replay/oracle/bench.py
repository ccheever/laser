import shutil


def measure(stage,tree,run):
    source=(tree/'loop/src/hourly/timings.rs').read_text()
    part=source[source.index('#[derive(Clone, Copy)]'):source.index('    pub(crate) fn read(')]
    (stage/'resolve.rs').write_text(part+'}\n')
    for f in ['oracle/bench.rs','oracle/packet.rs','oracle/adapter/simulate.rs']:
        shutil.copy(f,stage)
    src=tree/'loop/src/hourly'
    stock=(src/'replay.rs').read_text()
    (stage/'stock.rs').write_text(stock[stock.index('pub(super) type Run'):stock.index('pub(super) fn estimate')]+
                                  stock[stock.index('pub(super) fn simulate'):stock.index('pub(super) struct Projection')])
    jobs=(src/'schedule.rs').read_text()
    (stage/'jobs.rs').write_text(jobs[jobs.index('#[derive(Clone)]'):jobs.index('#[cfg(test)]\n#[path')])
    run(['rustc','--edition=2021','--cfg','test','-Awarnings','-O','bench.rs','-L','.','-lstatic=replay','-o','sample'],cwd=stage)
    print(run(['./sample'],cwd=stage),end='')
