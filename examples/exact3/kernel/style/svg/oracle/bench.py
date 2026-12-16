"""Time the shared ordered fallback workload and SVG origin projections."""
import json, os, runpy, shutil, subprocess, sys
from pathlib import Path
from statistics import median

sys.path.insert(0,str(Path('oracle').resolve()))
import check as c
from snapshot import validate
here=Path('svg/oracle')

def measure(bins):
    samples=[]
    expected=None
    for i in range(9):
        order=['stock','integrated','control']
        order=order[i%3:]+order[:i%3]
        if i%2: order.reverse()
        sample={}
        for key in order:
            exe=bins.get(key,bins['stock'])
            # Measure the child in a fresh time process. The driver's own
            # high water mark otherwise dominates these small executables.
            import re
            timer=shutil.which("time")
            options=["-l"] if sys.platform=="darwin" else ["-f","%M"]
            p=subprocess.run([timer,*options,exe],text=True,capture_output=True,check=True)
            rss=int(re.search(r"(\d+)\s+maximum resident set size",p.stderr)[1]) if sys.platform=="darwin" else int(p.stderr.strip())*1024
            *answers,total=p.stdout.splitlines()
            ns,checksum=map(int,total.split())
            if expected is None: expected=answers,checksum
            assert expected==(answers,checksum) and len(answers)==7
            sample[key]=dict(ns=ns,peak_rss_bytes=rss)
        print(sample,flush=True)
        samples.append(sample)
    return dict(calls=140000,warmup=7000,outputs=expected,samples=samples,
                paired_change_pct=median(100*(s['integrated']['ns']/s['stock']['ns']-1) for s in samples))

def main():
    report=c.report
    report['compiler_pin']=c.run('git','rev-parse',os.environ['LASER_PIN']+'^{commit}').strip()
    report['rustc']=c.run('rustc','--version').strip()
    report['base']=validate()
    import join
    source=join.prepare(c.work,c)
    c.abi.mkdir(exist_ok=True,parents=True)
    file=c.work/'style.lsrk'
    file.write_text(source)
    c.run(c.laser,'build',file,'--release','--lean','--emit-abi',c.abi,'--static-lib',c.abi/'libstyle.a','--json')
    c.run('rustc','-O','--edition=2021','--crate-name','laser_style','--crate-type','rlib',
          c.abi/'style.rs','-Lnative='+str(c.abi),'-lstatic=style','--out-dir',c.abi)
    flags=f'-Ldependency={c.abi} --extern=laser_style={c.abi}/liblaser_style.rlib'
    bins={'ordered_fallback':{},'svg_origin':{}}
    for folder in ('stock','integrated'):
        if (c.work/folder).exists(): shutil.rmtree(c.work/folder)
        w=c.workspace(folder)
        c.prepare_generator(w)
        ex=w/'kernel/style/examples'
        env=None
        if folder=='integrated':
            env=dict(RUSTFLAGS=flags)
            runpy.run_path(str(here/'overlay.py'))['apply'](w)
            runpy.run_path(str(here/'observe.py'))['install'](w/'kernel/style',True)
            shutil.copyfile('oracle/adapter/position_try.rs',w/'kernel/style/src/position_try.rs')
        original=Path('oracle/bench.rs').read_text()
        (ex/'ordered_fallback.rs').write_text(original)
        (ex/'svg_origin.rs').write_text((here/'bench.inc').read_text()+original[original.index('fn batch'):])
        for name in bins:
            c.cargo(folder,'build','-p','exact-kernel-style','--example',name,env=env)
            bins[name][folder]=c.target/folder/'release/examples'/name
    for name in bins:
        print(name)
        report[name]=measure(bins[name])
    Path('svg/baseline.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__': main()
