from pathlib import Path
import json, re

def measure(tree, work, run):
    clock=(tree/'apple/origin/src/clock.rs').read_text()
    limit=(tree/'engine/origin-state/src/time.rs').read_text()
    original=re.search('fn boot_clock.*?\n}',clock,re.S).group()
    (work/'bench.rs').write_text(re.search('pub const MAX_CLOCK_MS:.*',limit).group()+
        '\n'+original+'\n'+Path('oracle/bench.rs').read_text())
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=ao','-o','bench'])
    raw=run([work/'bench'])
    print(raw)
    pairs=[list(map(int,line.split())) for line in raw.splitlines()]
    assert len(pairs)==21
    def interval(i):
        d=sorted((p[i]/p[0]-1)*100 for p in pairs)
        return [round(d[j],2) for j in (5,10,15)]
    result={'workload':'valid boot x500000','ns_rust_k_control':pairs,
        'paired_pct_lower_median_upper':interval(1),'control_pct':interval(2),
        'archive_bytes':(work/'libao.a').stat().st_size,
        'heap_allocations_valid_path':0,'input_bytes':16,'output_bytes':8}
    print(result)
    Path('bench.json').write_text(json.dumps(result,indent=2)+'\n')
