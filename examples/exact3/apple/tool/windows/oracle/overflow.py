from pathlib import Path
from integration import work,reference,adapter

def check(run):
    def extract(text,start,end):
        i=text.index(start)
        return text[i:text.index(end,i)]
    stock=(reference/'build/window_hooks.rs').read_text()
    candidate=(adapter/'window_hooks.rs').read_text()
    bridge=(adapter/'bridge.rs').read_text()
    cols=(adapter/'columns.rs').read_text()
    prefix='pub(super) fn route_split_specs'
    source=Path('oracle/overflow.rs').read_text()
    source+='mod original {use super::exact_plan;\n'+extract(stock,prefix,'/// Extracts')+'}\n'
    source+='mod adapter {use super::{k,exact_plan};use k::LaserError;mod col {use super::exact_plan::Plan;\n'
    source+=extract(cols,'pub fn split_rows','pub fn raw')+'}\n'
    source+=extract(bridge,'fn loan','pub fn bytes')+extract(candidate,prefix,'pub(super) fn route_detent_specs')+'}\n'
    (work/'overflow.rs').write_text(source)
    results=[]
    for checks,debug in [('yes','no'),('no','yes')]:
        run(['rustc','--edition=2021','-Awarnings','-O','-C','overflow-checks='+checks,'-C','debug-assertions='+debug,'overflow.rs','-L','.','-l','static=windows','-o','overflow'])
        n=int(run(['./overflow']))
        assert n==(checks=='yes')
        results.append(dict(overflow_checks=checks,debug_assertions=debug,panics=n))
    return results
