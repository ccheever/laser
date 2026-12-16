import os, statistics, platform
from stage import lower, work, overlay, oracle

def bench(run):
    os.environ['DESIGN_LIB']=str(work)
    source=(oracle/'bench.rs').read_text()
    (lower/'examples/design_bench.rs').write_text(source)
    run('bench_build',['cargo','rustc','--offline','--locked','--release','-p','contract-lower','--example','design_bench','--','-Lnative='+str(work),'-lstatic=design'],overlay)
    samples=run('bench',[work.parent/'release/examples/design_bench'])
    print('pair,rust_ns,k_ns,control_ns\n'+samples)
    path=work/'bench.csv'
    path.write_text('pair,rust_ns,k_ns,control_ns\n'+samples)
    ratio=[int(k)/int(r) for _,r,k,_ in (line.split(',') for line in samples.splitlines())]
    for which in ('K','Rust'):
        opt='-l' if platform.system()=='Darwin' else '-v'
        print(run('memory_'+which,['/usr/bin/time',opt,work.parent/'release/examples/design_bench',which]))
    print('ratio median/min/max',statistics.median(ratio),min(ratio),max(ratio))

def fonts(run,lookups=False):
    from adapter.install import link
    src=lower/'src'
    link(src,work)
    def append(name,text):
        with (src/name).open('a') as f:
            f.write('\n'+text+'\n')
    def adapter(name):
        return (oracle/'adapter'/name).read_text()
    append('theme.rs','mod design_packet;')
    (src/'theme/design_packet.rs').write_text(adapter('projection.rs'))
    if lookups:
        from adapter.install import lend_frames_and_profiles
        lend_frames_and_profiles(lower,work)
        (src/'theme/design_scale.rs').write_text(adapter('scale.rs'))
        color=adapter('theme.rs')
        append('theme.rs','mod design_scale;')
        append('theme.rs',color[color.index('fn parses('):].replace('fn parses(', 'fn design_parses('))
        append('theme/rows.rs',adapter('scope.inc')+(oracle/'bench_lookup.rs').read_text())
        append('lib.rs','pub use theme::rows::bench_lookups;')
        tasks=('identifier','profile','columns')
        prefix='lookups'
    else:
        append('theme/rows.rs',adapter('row_loan.inc')+adapter('declared.inc'))
        classes=adapter('forest.inc')
        append('theme/scan.rs',classes[classes.index('fn design_class'):]+adapter('scan_fonts.inc'))
        append('theme/scan.rs',(oracle/'bench_fonts.rs').read_text())
        append('lib.rs','pub use theme::scan::bench_fonts;')
        tasks=('frame','declared')
        prefix='fonts'
    name='design_'+prefix+'_bench' if lookups else 'design_font_bench'
    (lower/'examples'/f'{name}.rs').write_text('fn main() { contract_lower::bench_'+prefix+'(); }\n')
    run(prefix+'_build',['cargo','build','--offline','--locked','--release','-p','contract-lower','--example',name],overlay)
    binary=work.parent/'release/examples'/name
    samples=run(prefix+'_bench',[binary])
    assert [line.split(',')[:2] for line in samples.splitlines()]==[[t,str(i)] for t in tasks for i in range(13)]
    (work/f'bench-{prefix}.csv').write_text('task,pair,rust_ns,k_ns,control_ns\n'+samples)
    print(samples)
    for arm in ('K','Rust'):
        opt='-l' if platform.system()=='Darwin' else '-v'
        print(run(prefix+'_memory_'+arm,['/usr/bin/time',opt,binary,arm]))
