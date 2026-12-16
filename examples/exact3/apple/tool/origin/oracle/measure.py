from pathlib import Path
import shutil

def measure(run,tree,work,trial=False):
    def source(path,begin,end):
        text=Path(path).read_text()
        start=text.index(begin)
        return text[start:text.index(end,start)]
    stock=source(tree/'apple/tool/src/build/account_origin.rs','pub(super) fn record','/// What of').replace('pub(super) ','')
    adapter=source('oracle/adapter/account.rs','pub(super) fn record','#[cfg(test)]')
    bridge=source('oracle/adapter/bridge.rs','pub fn bytes','pub fn asset')
    types=source('oracle/generated.rs','mod k {','struct Span').replace('include!("abi/group.rs");','include!("abi/group.rs");\n'+bridge)
    for name,body in [('stock',stock),('adapter',adapter),('types',types)]:
        (work/('benchmark_'+name+'.rs')).write_text(body)
    shutil.copyfile('oracle/record_bench.rs',work/'record_bench.rs')
    if trial:
        shutil.copyfile('oracle/reserved.rs',work/'reserved.rs')
        compare=Path('oracle/generated.rs').read_text()
        compare=types+'\ninclude!("reserved.rs");\n'+compare[compare.index('struct Span'):]
        compare=compare.replace("match record(&auth,&kept){","assert_eq!(reserved(&auth,&kept),record(&auth,&kept));\n        match record(&auth,&kept){")
        bench=(work/'record_bench.rs').read_text().replace("adapter::record","reserved")
        (work/'record_bench.rs').write_text('include!("reserved.rs");\n'+bench)
        (work/'compare.rs').write_text(compare)
        commands=['rustc','--edition=2021','-O','-Awarnings','compare.rs','-L','native=.','-l','static=origin']
        run(commands)
        Path('reserved-check.json').write_text(run(['./compare']))
    for flags,label in [(['--cfg','count'],'memory'),([], 'pairs')]:
        run(['rustc','--edition=2021','-O','-Awarnings','record_bench.rs','-L','native=.','-l','static=origin',*flags])
        data=run(['./record_bench'])
        print(data)
        Path(('reserved-' if trial else 'record-')+label+'.csv').write_text(data)
