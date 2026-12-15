"""Time the original private functions verbatim at native opt-level 3."""
from pathlib import Path
import json,os,shutil,statistics

def publication(run,D):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    auth=(src/'auth.rs').read_text()
    events=(src/'events.rs').read_text()
    def body(file,start):
        pos=file.index(start)
        return file[pos:file.index('\n}',pos)+2]
    reference=('mod active { pub mod events {\n'+body(events,'pub(crate) fn replace_once(')+'\n}}\n'
               +body(auth,'fn account_script(')+'\n')
    (D/'account.rs').write_text(reference)
    shutil.copy(src/'auth.js',D)
    shutil.copy('oracle/publication_bench.rs',D)
    run('rustc','--edition=2021','-Awarnings','-O',D/'publication_bench.rs',
        '-L',D,'-l','static=publication','-o',D/'publication_bench')
    lines=iter(run(D/'publication_bench').splitlines())
    result=dict(workload='1000 account_script calls',columns='rust_ns k_ns rust_control_ns checksum',
                k_buffer_bytes=32768,rustc=run('rustc','--version').strip(),
                compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'])
    for label in ['plain','paginated']:
        paged,length,capacity=map(int,next(lines).split())
        assert paged==int(label=='paginated')
        rows=[list(map(int,next(lines).split())) for _ in range(11)]
        diff=sorted(k-r for r,k,_,_ in rows)
        result[label]=dict(samples=rows,length=length,rust_output_capacity=capacity,
                           medians=list(map(statistics.median,zip(*rows))),paired=diff[5],interval=[diff[1],diff[9]])
    Path('publication-baseline.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

def owner(run,D):
    # Peak RSS includes the process and allocator. Keep the binaries equal.
    import re,sys
    os.environ['PAGE_ABI']=str(D/'active_store.rs')
    run('rustc','--edition=2021','-Awarnings','-O','oracle/owner_bench.rs',
        '-L',D,'-l','static=page','-o',D/'owner_bench')
    samples={}
    for line in run(D/'owner_bench','pair').splitlines():
        n,reps,r,k=map(int,line.split())
        samples.setdefault(n,dict(repetitions=reps,pairs=[]))['pairs'].append([r,k])
    assert len(samples)==3
    for data in samples.values():
        rows=data['pairs']
        assert len(rows)==11
        diff=sorted(k-r for r,k in rows)
        data.update(medians=list(map(statistics.median,zip(*rows))),paired=diff[5],interval=[diff[1],diff[9]])
    peaks={}
    if sys.platform=='darwin':
        for side in ('rust','k'):
            line=run('/usr/bin/time','-l',D/'owner_bench',side)
            peaks[side]=int(re.search(r'(\d+)\s+maximum resident set size',line)[1])
    result=dict(scope="Equivalent Rust index and projection vs K native owner, excluding lowering and JS. Nanoseconds per batch, Rust then K.",samples=samples,
                peak_rss_bytes_2048=peaks,compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'])
    Path('store-baseline.json').write_text(json.dumps(result,indent=2)+'\n')
    return result
