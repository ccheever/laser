from pathlib import Path
from check import providers,replay,work,native
from mutate import sweep

def run(rows):
    modules=[]
    def add(name,ops,prefix='',extra=''):
        data=[r for r in rows if r[0] in ops]
        assert data
        modules.append((name,prefix+Path(name+'.lsrk').read_text(),replay(data)+extra))
    add('style',['style'])
    add('video',['video','contract'],providers.base(),Path('oracle/video_checks.lsrk').read_text())
    add("pixels",["plain"],"",Path("oracle/pixel_checks.lsrk").read_text())
    add("corner",["corner"],providers.math())
    add('raster',['raster','blur'],providers.math()+Path('corner.lsrk').read_text(),Path('oracle/raster_checks.lsrk').read_text())
    add("metrics",["clamp","radius"],"",Path("oracle/metrics_checks.lsrk").read_text())
    add("paint",["census","colour"],"",Path("oracle/paint_checks.lsrk").read_text())
    add("observations",["reference","observe"],providers.base(),Path("oracle/observation_checks.lsrk").read_text())
    return sweep(work,native,modules)

def verify(rows):
    from collections import Counter
    results=run(rows)
    equivalent=Counter(tuple(line.split('\t')[:4]) for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:])
    totals={}
    for name,report in results.items():
        lines=[line.split('\t') for line in report['mutations'][1:]]
        assert lines and report['exit'] in [0,1]
        for file,line,kind,old,new,result,*_ in lines:
            if result=='SURVIVED':
                key=file,line,old,new
                if equivalent[key]<=0: raise ValueError(f'unexplained mutation: {key}')
                equivalent[key]-=1
            elif result!='refused': raise ValueError(result)
        totals[name]=dict(digest=report['digest'],compiler_pin=report['compiler_pin'],command=report['command'],seeded=len(lines),refused=sum(r[5]=='refused' for r in lines))
    assert not any(equivalent.values())
    assert set(totals)=={Path(p).stem for p in Path('order').read_text().splitlines()}
    return totals
