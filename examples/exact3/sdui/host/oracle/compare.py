from pathlib import Path
import os,re,json,ast

def compare(run,root,work):
    os.environ['SH_ABI']=str(work/'abi')
    ref=work/'stock'
    source=Path('oracle/compare.rs').read_text()+Path('oracle/generated.rs').read_text()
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
    libm=next(f for l in log.splitlines() if l.startswith('{') for f in json.loads(l).get('filenames',[]) if f.endswith('.rlib') and 'liblibm' in f)
    run(2,'cargo','rustc',*flags,'-p','exact-sdui-host','--example','sh_compare','--','-Lnative='+str(work/'abi'),'--extern','libm='+libm,cwd=ref)
    row,log=run(2,Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/sh_compare')
    print(log,flush=True)
    row['native_comparisons']=log.splitlines()
