"""Build the private serde types unchanged, using Cargo's pinned dependencies."""
from pathlib import Path
import os, itertools, re, json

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
    artifacts=run('cargo','test','--offline','--locked','--no-run','--message-format=json',
                  '-p','exact-static-web','--test=control_slice',cwd=work/'tree')
    paths={}
    deps=[]
    folders=set()
    for line in artifacts.splitlines():
        row=json.loads(line)
        if row['reason']!='compiler-artifact':continue
        name=row['target']['name']
        for entry in row['filenames']:
            path=Path(entry)
            if path.suffix=='.rlib':paths.setdefault(name,[]).append(path)
            if name in ['serde','serde_json','serde_derive','serde_core','itoa','memchr','zmij','indexmap','hashbrown','equivalent','foldhash','ryu']:
                folders.add(path.parent)
    for folder in sorted(folders):deps+=['-L','dependency='+str(folder)]
    def libs(name):
        return paths[name]
    args=['rustc','--edition=2021','-O',src,*deps,'-o',work/'reports']
    if compare:
        with src.open('a') as f:
            f.write('\nuse bindings::ffi as k;\n'+Path('oracle/adapter/value.rs').read_text())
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
