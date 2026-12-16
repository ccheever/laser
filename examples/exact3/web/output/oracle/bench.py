import json,os,sys,subprocess,statistics,re
from pathlib import Path
def benchmark(run,work,report):
    import shutil
    shutil.copy('oracle/bench.rs',work)
    shared=Path('../shared/adapter/file_map.rs').resolve(strict=True)
    (work/'host_map.rs').write_text('#[path="'+str(shared)+'"] mod file_map;\n')
    doc=Path('oracle/adapter/doc.rs').read_text()
    (work/'bench_adapter.rs').write_text(doc[doc.index('pub(crate) fn bytes'):doc.index('fn role(')])
    (work/'bench_delivery.rs').write_text('fn attach_k(canonical:Vec<u8>,files:&mut BTreeMap<String,Vec<u8>>){\n'+Path('oracle/adapter/delivery.rs').read_text())
    run('rustc','--edition=2021','-Awarnings','-O',work/'bench.rs','-L',work,'-lstatic=output','-o',work/'bench')
    def sample(engine):
        darwin=sys.platform=='darwin'
        args=['-l'] if darwin else ['-v']
        p=subprocess.run(['/usr/bin/time',*args,work/'bench',engine],text=True,capture_output=True,check=True)
        ns,n=map(int,p.stdout.split())
        rss=re.search(r'(\d+)\s+maximum resident' if darwin else r'Maximum resident set size \(kbytes\): (\d+)',p.stderr)
        return dict(ns=ns,bytes=n,rss_bytes=int(rss[1])*(1 if darwin else 1024))
    pairs=[]
    for i in range(9):
        row={key:sample(key) for key in (['rust','k'] if i%2 else ['k','rust'])}
        row['control']=sample('rust')
        assert len(set(v['bytes'] for v in row.values()))==1
        print(row,flush=True)
        pairs.append(row)
    ratios=sorted(r['k']['ns']/r['rust']['ns'] for r in pairs)
    result=dict(host=report['host'],compiler=report['compiler'],workload='1000 root and nested HTML attachments',pairs=pairs,
                median=statistics.median(ratios),interval=[ratios[1],ratios[-2]])
    Path('baseline.json').write_text(json.dumps(result,indent=2)+'\n')
