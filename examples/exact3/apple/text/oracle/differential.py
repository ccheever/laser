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
        adapter=(root/'oracle/adapter/mac.rs').read_text()
        marker="fn measure(&self, request: &Measurement<'_>) -> Metrics {"
        assert adapter.count(marker)==1
        adapter=adapter.replace(marker,marker+'''
        if crate::SKIP.with(|s|s.get()) {return self.platform.measure(request);}''')
        code='thread_local! {static SKIP: std::cell::Cell<bool>=std::cell::Cell::new(std::env::args().nth(2).is_some());}\n'+code.replace('// CANDIDATE',adapter)
        libraries=['bucket']
    else:raise ValueError(name)
    module='trace_'+name
    path=tree/'apple/examples'/(module+'.rs')
    for lib in libraries:
        code=f'#[allow(dead_code,unused_imports)] #[path="{work}/{lib}abi/{lib}.rs"] mod {lib}_k;\n#[link(name="{lib}",kind="static")] extern "C" {{}}\n'+code
    path.parent.mkdir(exist_ok=True)
    path.write_text(code)
    try:
        run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--example',module,'--','-O','-Lnative='+str(work)],cwd=tree)
        out=run([work.parent/('debug/examples/'+module),str(count)])
        if name=='window':
            total,low=map(int,out.split())
            assert min(total,low)>=count
            failure=run([work.parent/('debug/examples/'+module),'1','skip'],negative=True)
            assert commands[-1]['exit']==17 and failure.startswith('cache mismatch ')
            return dict(measurements=total,per_binding=low,adapter_skip_refused=True)
        n=int(out)
        assert n>=count
        return n
    finally:
        path.unlink()

def adapter_width():
    # Inject the witness in the generated binding after a successful K call.
    # The adapter's real callback and all its inputs are otherwise unchanged.
    binding=(work/'styledabi/styled.rs').read_text()
    start=binding.index('pub fn r#publish(')
    end=binding.index('Ok(pair as u32)',start)
    binding=binding[:end]+'''if std::env::args().nth(1).unwrap()!="stock" {arg_loan[0]^=1;}
        '''+binding[end:]
    test_binding=work/'width_binding.rs'
    test_binding.write_text(binding)
    original=(Path(os.environ['RUST_TREE'])/'apple/src/text.rs').read_text()
    offer=original.split('let width = match r.width {')[1].split('};')[0]
    adapter=(root/'oracle/adapter/styled.rs').read_text().replace('PlatformStyledMeasure','Candidate')
    assert adapter.count('// CANVAS')==1
    adapter=adapter.replace('// CANVAS','''let width=if std::env::args().nth(1).unwrap()=="substitute" {
            use AxisOffer::*;
            use WhiteSpace::{Nowrap,Pre};
            let p=r.paragraph;
            match r.width {'''+offer+'''}
        } else {width};''')
    code=(root/'oracle/paired.rs').read_text().split('fn edge(')[0]
    code=code.replace('// INPUT',(root/'oracle/adapter/input.rs').read_text()).replace('// CANDIDATE',adapter)
    path=tree/'apple/examples/trace_width.rs'
    path.parent.mkdir(exist_ok=True)
    prefix=f'#[allow(dead_code,unused_imports)] #[path="{test_binding}"] mod styled_k;\n#[link(name="styled",kind="static")] extern "C" {{}}\n'
    path.write_text(prefix+code+(root/'oracle/width.rs').read_text())
    try:
        run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--example','trace_width','--','-O','-Lnative='+str(work)],cwd=tree)
        exe=work.parent/'debug/examples/trace_width'
        counts={}
        for mode in ['stock','perturb','substitute']:
            negative=mode=='substitute'
            total,lost=map(int,run([exe,mode],negative=negative).split())
            assert total>0 and lost==(total if negative else 0)
            assert commands[-1]['exit']==(17 if negative else 0)
            counts[mode]=total
        assert len(set(counts.values()))==1
        return counts
    finally:path.unlink()
