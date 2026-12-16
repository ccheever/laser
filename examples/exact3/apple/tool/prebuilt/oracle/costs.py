"""Run after oracle/generate.py. The archive and emitted references stay in scratch."""
import json,os,subprocess,re,statistics
from pathlib import Path
import pack
d=Path(os.environ['TMPDIR'])
s=(d/'generated.rs').read_text().replace('fn main(){','fn generate_main(){')
(d/'costs.rs').write_text(s+'\n'+Path('oracle/costs.rs').read_text())
lib=max(Path(os.environ['CARGO_TARGET_DIR']).glob('debug/**/libserde-*.rlib'),key=lambda p:p.stat().st_mtime)
subprocess.run(pack.compile_cmd('costs')+['-O','--extern','serde='+str(lib),'-L.','-lstatic=prebuilt'],cwd=d,check=True)
samples=[[] for _ in range(2)]
for row in subprocess.check_output(['./costs','paired'],cwd=d,text=True).splitlines():
    j,r,k,c=row.split()
    samples[int(j)//2].append([float(r),float(k),float(c)])
def peak(j):
    r=subprocess.run(['/usr/bin/time','-l','./costs',str(j)],cwd=d,capture_output=True,text=True,check=True)
    return int(re.search(r'(\d+)\s+maximum resident set size',r.stderr)[1])
result={}
for j,name in enumerate(['graph64','holder']):
    rows=samples[j]
    delta=[k-r for r,k,c in rows]
    result[name]=dict(rust_k_control_ns=rows,median=[statistics.median(col) for col in zip(*rows)],
        delta_median_ns=statistics.median(delta),delta_range_ns=[min(delta),max(delta)],
        control_delta_ns=statistics.median(c-r for r,k,c in rows),process_peak_rss_bytes=[peak(2*j),peak(2*j+1)])
    print(name,result[name]['median'],result[name]['delta_range_ns'],result[name]['process_peak_rss_bytes'])
Path('costs.json').write_text(json.dumps(result,indent=2)+'\n')
