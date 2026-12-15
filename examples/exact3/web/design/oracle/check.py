import json, os, platform, random, re, statistics, subprocess, sys
from stage import root, work, stage
from replay import replay

laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'

def run(*args):
    print('>',*args,flush=True)
    return subprocess.check_output(args,cwd=work,text=True)

def bench():
    (work/'bench.rs').write_bytes((root/'oracle/bench.rs').read_bytes())
    run('rustc','--edition=2021','-O','--extern','design=libdesign.rlib','bench.rs','-o','bench')
    p=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0
    pairs=list(map(json.loads,p.stdout.read().splitlines()))
    rng=random.Random(324)
    def estimate(i,j):
        change=[100*(a[i]/a[j]-1) for a in pairs]
        samples=sorted(statistics.median(rng.choices(change,k=len(change))) for _ in range(4000))
        return [round(v,2) for v in (statistics.median(change),samples[100],samples[3899])]
    report=dict(workload='50000 alternating retained regions, reverse order on odd samples',
                columns=['Rust borrowed','K borrowed','Rust shipping','Rust control'],ns=pairs,
                combined_peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),
                percent_median_bootstrap95=dict(k_vs_borrowed=estimate(1,0),k_vs_shipping=estimate(1,2),noise=estimate(3,0)))
    print(json.dumps(report,indent=2))
    (root/'baseline.json').write_text(json.dumps(report,indent=2)+'\n')

def build():
    stage()
    log=run(laser,'verify','design.lsrk','--lean')
    (work/'verify.log').write_text(log)
    approved,total=map(int,re.search(r'LEAN CHECKED .*?(\d+)/(\d+) sites',log).groups())
    out=run(laser,'build','design.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdesign.a')
    print(out)
    run('rustc','--edition=2021','--crate-name','design','--crate-type=rlib','-O','abi/design.rs','-L','.','-l','static=design','-o','libdesign.rlib')
    return dict(command='laser verify design.lsrk --lean',approved=approved,residual=total-approved,
                release='laser build design.lsrk --release --lean --emit-abi abi --static-lib libdesign.a')

def main():
    if mode=='replay': return replay()
    subprocess.run(['python3','-B','../../base/refresh.py','vendor/base'],cwd=root,check=True)
    result=build()
    if mode=='build': return
    from harvest import harvest
    for name,data in harvest():
        assert data and data==(root/f'oracle/{name}.tsv').read_bytes(),name
    if mode=='bench': return bench()
    sweep=int(run('./vectors','sweep'))
    assert sweep>=1000000
    evidence=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
                  rustc=run('rustc','--version').strip(),host=platform.platform(),
                  rung1=result,replay=replay(),wasm=replay(True),
                  sweep=dict(command='./vectors sweep',passed=sweep))
    if mode=='checkpoint':
        evidence['integration']={n:json.loads((work/(n+'.json')).read_text()) for n in ['reference','linked','dependent']}
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    main()
