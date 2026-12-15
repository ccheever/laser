"""Compile only the measured functions with optimizations. Reuse Cargo dependencies."""
from pathlib import Path
import shutil,sys,subprocess,re,json
from join_wn import root
src=root/'oracle'
def measure(tree,flags,run):
    ref=tree/'contract/lower/src'
    text=(ref/'warnings.rs').read_text()
    element=(src/'vectors.rs').read_text()
    shutil.copy(ref/'warnings/tabs.rs','tabs.rs')
    Path('project.rs').write_text((src/'adapter/project.rs').read_text().split('use crate::routes::NavPlace;')[0])
    Path('bench.rs').write_text((src/'bench.rs').read_text()+'\n'+text[text.index('fn has('):text.index('// Document metadata')]+element[element.index('fn element('):element.index('pub(super) fn run')])
    run('ffi','rustc','--edition=2024','--crate-name','wn_ffi','--crate-type=rlib','-O','abi/nav.rs')
    run('driver','rustc','--edition=2021','-O','bench.rs',*flags,'--extern','wn_ffi=libwn_ffi.rlib','-L','.','-lstatic=nav')
    samples=[]
    for i in range(4):
        sample={}
        for mode in (['rust','k','pack'] if i%2==0 else ['pack','k','rust']):
            mac=sys.platform=='darwin'
            args=['-l'] if mac else ['-f','%M maximum resident set size']
            out=run(f'time-{mode}-{i}','/usr/bin/time',*args,'./bench',mode)
            n,ns=map(int,re.search(r'^'+mode+r' (\d+) (\d+)',out,re.M).groups())
            rss=int(re.search(r'(\d+)\s+maximum resident set size',out)[1])
            sample[mode]=dict(ns=ns,iterations=n,rss_bytes=rss if mac else rss*1024)
        print('two search tabs',sample,flush=True)
        samples.append(sample)
    Path('bench.json').write_text(json.dumps(samples,indent=2))
