from stage import root,work
import os
import subprocess

def checked(name,binding,driver,ops):
    # The counters go immediately after each native call in a test-only
    # binding. Neither the shipping binding nor the timing build has them.
    raw=(work/binding).read_text()
    import re
    def instrument(match):
        i=int(match[1])
        return match[0]+f'\n        crate::SEEN.fetch_or({1<<i},std::sync::atomic::Ordering::Relaxed);'
    traced,n=re.subn(r'(?m)^ +(?:let pair = |status\()unsafe \{ method(\d+)\(.*$',instrument,raw)
    assert n==len(ops)
    state='\npub static SEEN: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);\n'
    for variant,src in [('trace',traced),('probe',raw)]:
        (work/'mapcheck.rs').write_text(src+state)
        subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name',name,
                        '-O','mapcheck.rs','-L','.','-l','static='+name,'-o','libmapcheck.rlib'],cwd=work,check=True)
        subprocess.run(['rustc','--edition=2021','-O','--extern',name+'=libmapcheck.rlib',
                        driver,'-o',variant],cwd=work,check=True)
    subprocess.run(['./trace','ok'],cwd=work,check=True)
    refused=[]
    for op in ops:
        r=subprocess.run(['./trace',op],cwd=work,text=True,capture_output=True)
        assert r.returncode!=0 and 'bypass '+op in r.stderr,r
        refused.append(op)
    count=int(subprocess.check_output(['./probe','sweep'],cwd=work))
    assert count>=1000000
    return count,refused

def measure(group,binary='./probe'):
    import json, random, statistics, sys
    pairs=list(map(json.loads,subprocess.check_output([binary,'timing'],cwd=work,text=True).splitlines()))
    rng=random.Random(815)
    def estimate(i):
        delta=[100*(row[i]/row[0]-1) for row in pairs]
        b=sorted(statistics.median(rng.choices(delta,k=len(delta))) for _ in range(4000))
        return [round(x,2) for x in (statistics.median(delta),b[100],b[3899])]
    def peak(i):
        proc=subprocess.Popen([binary,'peak',str(i)],cwd=work)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
        return usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    tasks=dict(values='4000 source edit tables with two styles, one typed site, a digest and CSS',styles='6000 comparisons of two installed single-sheet shapes with changed CSS, document rendering and paired-color fork',imports='300 cycles collecting 32 reverse input paths with 200-byte values, reading each and producing overlays')
    adapter=group=='values'
    result=dict(workload=tasks[group],
                columns=['Rust pinned','K adapter' if adapter else 'K native owner','Rust repeat'],ns=pairs,
                peak_rss_bytes=[peak(i) for i in range(3)],
                percent_median_bootstrap95={'adapter' if adapter else 'owner':estimate(1),'noise':estimate(2)})
    (root/(group+'.json')).write_text(json.dumps(result,indent=2)+'\n')
    print(result['percent_median_bootstrap95'],result['peak_rss_bytes'])
