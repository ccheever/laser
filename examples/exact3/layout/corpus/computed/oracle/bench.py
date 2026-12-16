from group import *
from linked import imports
from source import read
from statistics import median

def measure():
    source=OUT/'computed.lsrk'
    source.write_text(imports()+production('computed'))
    native(source)
    exe=compile_oracle('computed_bench',read('bench'),libraries=['computed'])
    # Isolate peak RSS from Cargo and rustc. One short-lived observer
    # collects the high-water mark for exactly one child.
    sample="""import json,resource,subprocess,sys
ns=int(subprocess.check_output(sys.argv[1:]))
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(json.dumps(dict(ns=ns,peak_bytes=rss if sys.platform=='darwin' else rss*1024)))"""
    pairs=[]
    for i in range(7):
        order=['rust','k'] if i%2==0 else ['k','rust']
        row={key:json.loads(run(sys.executable,'-c',sample,exe,key)) for key in order}
        pairs.append(row)
        print(row,flush=True)
    stats={key:{m:median(r[key][m] for r in pairs) for m in ['ns','peak_bytes']} for key in order}
    report=dict(workload='computed agreement',calls_per_sample=35000,warmup_calls=35000,
                pairs=pairs,median=stats,host=platform.platform(),compiler_pin=os.environ['K_PIN'],
                exact3_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').decode().strip())
    Path('computed/bench.json').write_text(json.dumps(report,indent=2)+'\n')
    print(stats)

if __name__=='__main__': measure()
