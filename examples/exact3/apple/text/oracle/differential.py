"""Use original cargo types and the compiled candidate in a single process."""
from build import *
from probe import tree

def paired(name,count):
    code=(root/'oracle'/(name+'.rs')).read_text()
    if name=='paired':
        candidate=(root/'oracle/adapter/styled.rs').read_text().replace('PlatformStyledMeasure','Candidate')
        inputs=(root/'oracle/adapter/input.rs').read_text()
        code=code.replace('// INPUT',inputs).replace('// CANDIDATE',candidate)
        libraries=['styled']
    elif name=='window':
        src=(Path(os.environ['RUST_TREE'])/'apple/src/mac_text.rs').read_text()
        stock=src[:src.index('pub(super) fn for_plan')]+src[src.index('fn cached('):src.index('#[cfg(test)]')]
        code=code.replace('// STOCK',stock).replace('// INPUT',(root/'oracle/adapter/input.rs').read_text())
        code=code.replace('// CANDIDATE',(root/'oracle/adapter/mac.rs').read_text())
        libraries=['bucket']
    else:raise ValueError(name)
    module='trace_'+name
    path=tree/'apple/examples'/(module+'.rs')
    for lib in libraries:
        code=f'#[allow(dead_code,unused_imports)] #[path="{work}/{lib}abi/{lib}.rs"] mod {lib}_k;\n#[link(name="{lib}",kind="static")] extern "C" {{}}\n'+code
    path.write_text(code)
    try:
        run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--example',module,'--','-O','-Lnative='+str(work)],cwd=tree)
        out=run([work.parent/('debug/examples/'+module),str(count)])
        if name=='window':
            total,low=map(int,out.split())
            assert min(total,low)>=count
            return dict(measurements=total,per_binding=low)
        n=int(out)
        assert n>=count
        return n
    finally:
        path.unlink()
