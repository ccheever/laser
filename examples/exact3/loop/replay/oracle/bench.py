import shutil


def prepare(stage,tree):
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


def measure(stage,tree,run):
    prepare(stage,tree)
    run(['rustc','--edition=2021','--cfg','test','-Awarnings','-O','bench.rs','-L','.','-lstatic=replay','-o','sample'],cwd=stage)
    print(run(['./sample'],cwd=stage),end='')

def matrix(c):
    stage=c.stage
    prepare(stage,c.tree)
    source=(stage/'bench.rs').read_text()
    (stage/'matrix.rs').write_text(source[:source.index('fn pair')]+
        source[source.index('mod schedule'):source.index('use std::alloc')]+
        (c.root/'oracle/matrix.rs').read_text())
    checks=[]
    for debug in ['yes','no']:
        for overflow in ['yes','no']:
            c.run(['rustc','--edition=2021','--cfg','test','-Awarnings','-O',
                   '-Cdebug-assertions='+debug,'-Coverflow-checks='+overflow,'matrix.rs',
                   '-L','.','-lstatic=replay','-o','matrix'],cwd=stage)
            log=c.run(['./matrix',overflow],cwd=stage)
            assert f"MATRIX {str(debug=='yes').lower()} {str(overflow=='yes').lower()} 49" in log
            checks.append(dict(debug=debug,overflow=overflow,float_pairs=49,panic_trace=True))
    return checks
