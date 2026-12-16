"""Separate process high water marks for the optimized memory-history rewrite."""
import os, platform, json, statistics, subprocess
from pathlib import Path
import vectors

tmp=Path(os.environ['TMPDIR'])
vectors.extract(tmp)
os.environ['BINDINGS']=str(tmp/'publication.rs')
binary=tmp/'footprint'
subprocess.run(['rustc','oracle/footprint.rs','--edition=2021','-O','-Awarnings','-L',tmp,
                '-lstatic=publication','-o',binary],check=True)
def sample(arm,copies,reps):
    output=tmp/('footprint.'+arm)
    elapsed=tmp/'footprint.ns'
    args=list(map(str,[binary,arm,copies,reps,output,elapsed]))
    pid=os.posix_spawn(str(binary),args,os.environ)
    _,rc,usage=os.wait4(pid,0)
    assert rc==0
    size,ns=map(int,elapsed.read_text().split())
    rss=usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024)
    return size,ns,rss,output.read_bytes()

result=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            host=platform.platform(),columns=['rust_ns','k_ns','rust_repeat_ns',
                                             'rust_rss_bytes','k_rss_bytes','rust_repeat_rss_bytes'])
for copies,reps in [(1,1000),(16384,2)]:
    rows=[]
    for i in range(11):
        arms=['rust','k'] if i%2==0 else ['k','rust']
        pair={a:sample(a,copies,reps) for a in arms}
        r,k,t=pair['rust'],pair['k'],sample('rust',copies,reps)
        assert r[0]==k[0]==t[0] and r[3]==k[3]==t[3]
        rows.append([r[1],k[1],t[1],r[2],k[2],t[2]])
    def quartiles(col):
        return statistics.quantiles([100*(row[col]/row[0]-1) for row in rows],n=4,method='inclusive')
    summary=dict(input_bytes=r[0],output_bytes=len(r[3]),iterations=reps,
        paired_change_pct_quartiles=quartiles(1),rust_repeat_pct_quartiles=quartiles(2),
        median_rss_bytes=[statistics.median(row[i] for row in rows) for i in [3,4,5]])
    print(summary,flush=True)
    result[str(copies)]=dict(**summary,samples=rows)
(tmp/'footprint.json').write_text(json.dumps(result,indent=2)+'\n')
