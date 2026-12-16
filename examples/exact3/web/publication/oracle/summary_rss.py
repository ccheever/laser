"""Run after check.sh bench. Include identical input rows and process startup."""
import json, os, platform, statistics, subprocess
from pathlib import Path

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'publication'
binary=work/'summary_rss'
env=dict(os.environ,BINDINGS=str(work/'publication.rs'),TMPDIR=str(work))
subprocess.run(['rustc','oracle/summary_rss.rs','--edition=2021','-O','-Awarnings',
                '-L',work,'-lstatic=publication','-o',binary],env=env,check=True)

def sample(n,arm):
    dst=work/('summary-output-'+arm)
    pid=os.posix_spawn(str(binary),[str(binary),str(n),arm,str(dst)],env)
    _,status,usage=os.wait4(pid,0)
    assert status==0
    return usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024),dst.read_bytes()

report=dict(compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],host=platform.platform(),
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            columns=['rust_rss_bytes','k_rss_bytes','rust_repeat_rss_bytes'])
for n in (1000,10000,40000):
    samples=[]
    for i in range(11):
        pair={arm:sample(n,arm) for arm in (['k','rust'] if i%2 else ['rust','k'])}
        r,k,t=pair['rust'],pair['k'],sample(n,'rust')
        assert r[1]==k[1]==t[1] and len(r[1])==16*n-2
        samples.append([r[0],k[0],t[0]])
    medians=list(map(statistics.median,zip(*samples)))
    report[str(n)]=dict(median_bytes=medians,samples=samples)
    print(n,medians)
(work/'summary-rss.json').write_text(json.dumps(report,indent=2)+'\n')
