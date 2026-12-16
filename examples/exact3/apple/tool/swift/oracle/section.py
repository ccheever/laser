"""Run outside the normal differential check. Use the same linked adapter retry policy."""
from pathlib import Path
import csv,random,statistics
from check import work,source,tree,laser,run
def main():
    d=work/'section'
    d.mkdir(exist_ok=True)
    (d/'session.lsrk').write_text(source()+'\n'+Path('oracle/section.lsrk').read_text())
    (d/'types.lsrk').write_bytes((work/'types.lsrk').read_bytes())
    run(laser,'build','session.lsrk','--release','--lean','--static-lib','libsession.a','--emit-abi','abi',cwd=d)
    (d/'k.rs').write_text(Path('oracle/adapter/io.rs').read_text().replace('"swift.rs"','"abi/session.rs"'))
    (d/'section.rs').write_bytes(Path('oracle/section.rs').read_bytes())
    s=(tree/'apple/tool/src/build/window_hooks.rs').read_text()
    def item(name):
        a=s.index(name)
        return s[a:s.index('\n}',a)+2]
    (d/'original.rs').write_text(item('fn swift_detent_expr')+'\n'+item('pub(super) fn emit_session_hooks'))
    for mode,flags in [('session-pairs',[]),('session-heap',['--cfg','allocations'])]:
        run('rustc','-Awarnings','--edition=2021','-O',*flags,'section.rs','-L','.','-lstatic=session',cwd=d)
        data=run('./section',cwd=d)
        (d/(mode+'.csv')).write_text(data)
        if flags: print(data)
    rows=list(csv.DictReader((d/'session-pairs.csv').read_text().splitlines()))
    rng=random.Random(10)
    for size in sorted(set(a['rows'] for a in rows)):
        for measure in ('k_ns','rust_control_ns'):
            ratio=[int(a[measure])/int(a['rust_ns']) for a in rows if a['rows']==size]
            dist=sorted(statistics.median(rng.choices(ratio,k=len(ratio))) for _ in range(5000))
            print(size,measure,len(ratio),statistics.median(ratio),dist[125],dist[4874])

if __name__=='__main__':main()
