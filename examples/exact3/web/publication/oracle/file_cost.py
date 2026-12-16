"""Fresh-process cost of building the page map and document set after projection."""
from pathlib import Path
import json, os, platform, statistics, subprocess
import file_bridge

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'publication'
source=work/'file_cost.rs'
source.write_text(file_bridge.imports()+Path('oracle/file_cost.rs').read_text())
binary=work/'file_cost'
env=dict(os.environ,BINDINGS=str(work/'publication.rs'),TMPDIR=str(work))
subprocess.run(['rustc','--edition=2021','-Awarnings','-O',source,'-L',work,
                '-lstatic=publication','-o',binary],check=True,env=env)
def sample(n,order,arm):
    dst=work/'file_cost.ns'
    pid=os.posix_spawn(str(binary),[str(binary),str(n),order,arm,str(dst)],env)
    _,status,usage=os.wait4(pid,0)
    assert status==0
    return int(dst.read_text()),usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024)

report=dict(compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],host=platform.platform(),
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            columns=['rust_ns','k_ns','rust_repeat_ns','rust_rss_bytes','k_rss_bytes','rust_repeat_rss_bytes'])
for n in (128,1024,4096,16384,65536):
    for order in ('sorted','reverse'):
        samples=[]
        for i in range(11):
            pair={a:sample(n,order,a) for a in (['k','rust'] if i%2 else ['rust','k'])}
            r,k,t=pair['rust'],pair['k'],sample(n,order,'rust')
            samples.append([r[0],k[0],t[0],r[1],k[1],t[1]])
        medians=list(map(statistics.median,zip(*samples)))
        def ratios(col):
            return statistics.quantiles([row[col]/row[0] for row in samples],n=4,method='inclusive')
        report[f'{n}-{order}']=dict(medians=medians,samples=samples,paired_ratio=ratios(1),repeat_ratio=ratios(2))
        print(n,order,medians,ratios(1),flush=True)
(work/'file-cost.json').write_text(json.dumps(report,indent=2)+'\n')
