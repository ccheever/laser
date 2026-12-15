import json, os, statistics as stats
from pathlib import Path

def bench(work,root,run):
    # Compile the original const function without optimizing a full publisher.
    source=(root/'web/src/events.rs').read_text()
    names=json.loads((root/'plan/tables/format.json').read_text())['enums']['EventKind']
    variants=[n.capitalize() for n in names]
    (work/'disposition.rs').write_text(
        '#[derive(Clone,Copy)] #[repr(u8)] enum EventKind {'+','.join(variants)+'}\n'
        +'const EVENTS:[EventKind;'+str(len(names))+']=['+
        ','.join('EventKind::'+s for s in variants)+'];\n'+
        source[source.index('#[derive'):source.index('pub(crate) fn admit(')])
    (work/'bench.rs').write_text(Path('oracle/bench.rs').read_text())
    run('rustc','--edition=2021','-O',work/'bench.rs','-L',work,'-lstatic=webevents','-o',work/'bench')
    measurement=json.loads(run('python3','-B','oracle/measure.py',work/'bench'))
    rows=measurement['samples']
    diff=sorted(100*(k/r-1) for r,k,_,_ in rows)
    report=dict(workload='1840000 wire dispositions per sample',columns=['rust_ns','k_ns','rust_control_ns','sum'],
        samples=rows,median_delta_pct=stats.median(diff),median_interval_pct=[diff[3],diff[-4]],
        control_pct=stats.median(100*(c/r-1) for r,k,c,_ in rows),
        combined_peak_rss_bytes=measurement["peak_rss_bytes"],
        heap_bytes_per_call=0, native_archive_bytes=(work/'libwebevents.a').stat().st_size)
    report.update(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
                  rustc=run('rustc','--version').strip())
    print(json.dumps(report))
    Path('baseline.json').write_text(json.dumps(report,indent=2)+'\n')
