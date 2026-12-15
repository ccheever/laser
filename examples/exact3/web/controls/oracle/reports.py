"""Build the private serde types unchanged, using Cargo's pinned dependencies."""
from pathlib import Path
import os, itertools, re

def reference(work,rust,run,compare=False):
    c=rust/'web/src/control'
    def part(path,start,end):
        text=path.read_text()
        a=text.index(start)
        return text[a:text.index(end,a)]
    needs=part(c/'needs.rs','#[derive','impl Needs')
    decision=part(c/'admission.rs','#[derive(Clone, Copy, serde::Serialize)]','/// The terminal')
    location=part(rust/'diag/src/lib.rs','pub struct Range {','impl Range {')
    src=work/'reports.rs'
    constants=''.join(re.search(r'const '+name+r': [^\n]+',(c/'admission.rs').read_text())[0]+'\n' for name in ['WRITER_ABSENT','AWAITED'])
    src.write_text(constants+'use std::collections::BTreeSet;\nmod admission {'+decision+'}\n'+
        'mod exact_diag {#[derive(serde::Serialize)]'+location+'}\n'+needs+Path('oracle/reports.rs').read_text())
    target=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    deps=[]
    for name in ['serde','serde_json','serde_derive','serde_core','itoa','memchr','zmij','indexmap','hashbrown','equivalent','foldhash','ryu']:
        for d in sorted((target/'build'/name).glob('*/out')):
            deps+=['-L','dependency='+str(d)]
    if (target/'deps').is_dir(): deps+=['-L','dependency='+str(target/'deps')]
    def libs(name):
        return sorted((target/'build'/name).glob('*/out/lib'+name+'-*.rlib'))+sorted((target/'deps').glob('lib'+name+'-*.rlib'))
    args=['rustc','--edition=2021','-O',src,*deps,'-o',work/'reports']
    if compare:
        os.environ['BINDINGS']=str(work/'controls.rs')
        args+=['--cfg','compare','-L',str(work),'-lstatic=controls']
    error='Build exact-static-web first'
    for s,j in itertools.product(libs('serde'),libs('serde_json')):
        try:
            run(*args,'--extern','serde='+str(s),'--extern','serde_json='+str(j))
        except RuntimeError as exc:
            error=str(exc)
            continue
        return run(work/'reports',c/'admission.json')
    raise RuntimeError(error)
