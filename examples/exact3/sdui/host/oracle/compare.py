from pathlib import Path
import os,re,ast
from artifacts import artifacts,executable

def compare(run,root,work):
    os.environ['SH_ABI']=str(work/'abi')
    ref=work/'stock'
    source=Path('oracle/compare.rs').read_text()+Path('oracle/generated.rs').read_text()
    source+='\n'+Path('oracle/writers.rs').read_text()
    # Reuse the actual chart adapter with the stock crate's argument and
    # result types. Inherent methods belong to the defining crate.
    adapter=Path('oracle/adapter/chart.rs').read_text()
    source+='\nmod chart_adapter {\nuse exact_sdui_host::{ChartHitTarget,ChartVectorLowering,ChartMark};\n'
    source+=adapter[:adapter.index('impl ChartMark')]+adapter[adapter.index('pub fn scrub_nearest'):]+'\n}\n'
    for name,pat in [('PRJ','sh_recode\\(b: '),('SDV','sh_roundtrip\\(b: '),('MATH','sh_math\\(ast: '),('DGL','sh_diagram\\(wire: b".*?", spec: ')]:
        items=re.findall(pat+'(b"[^"]*")',Path('oracle/vectors.lsrk').read_text())
        vals=[ast.literal_eval(x) for x in items]
        best=max(vals,key=len)
        if name=='SDV': best=vals[1]
        source+=f'\nconst {name}:&[u8]=&{list(best)};'
    chart=(ref/'sdui/host/src/chart.rs').read_text()
    chart=re.sub(r'\b(mid|start|a|b)\.(cos|sin)\(\)',r'libm::\2(\1)',chart)
    chart=chart.replace('(step * 0.25).tan()', 'libm::tan(step * 0.25)')
    assert not re.search(r'\.(cos|sin|tan)\(',chart)
    source+='\nmod portable {\n'+chart+'\n}\n'
    for name in ('bridge','project'):
        source=source.replace('/*'+name+'*/',Path('oracle/adapter/'+name+'.rs').read_text())
    (ref/'sdui/host/examples/sh_compare.rs').write_text(source)
    flags=['--release','--offline','--locked']
    _,log=run(2,'cargo','build',*flags,'-p','libm','--message-format=json',cwd=ref)
    libm=next(f for r in artifacts(log) if r['target']['name']=='libm' for f in r['filenames'] if f.endswith('.rlib') and 'liblibm' in f)
    _,log=run(2,'cargo','rustc',*flags,'--message-format=json','-p','exact-sdui-host','--example','sh_compare','--','-Lnative='+str(work/'abi'),'--extern','libm='+libm,cwd=ref)
    row,log=run(2,executable(log,'sh_compare'))
    print(log,flush=True)
    row['native_comparisons']=log.splitlines()
