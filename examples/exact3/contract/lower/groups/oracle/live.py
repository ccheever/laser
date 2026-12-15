"""Replay the additional reference stimuli through the Rust-facing functions."""
from pathlib import Path
import os,json,shutil,sys
import tree
library=tree.work
tree.work=library/'extra'
tree.overlay=tree.work/'tree'
from runtime import stage,install,link,here,cargo,work,overlay

def check():
    src=stage()
    install(src)
    link(library,overlay)
    cases=(here/'cases.rs').read_text()
    original='let output=class_plan(attrs,&class,at());capture(77,&w,output.len() as u32,&output);'
    assert cases.count(original)==1
    cases=cases.replace(original,'let v=bytes(77,&w);let _=apply_class_plan(&v,&class,at(),&|_|None);')
    (src/'grouped/group_cases.rs').write_text(cases)
    with (src/'grouped.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod group_cases;\n')
    bridge=src/'group_bridge.rs'
    source=bridge.read_text()
    capture=(here/'record.rs').read_text().split('pub(crate) fn selected')[0]
    source=source.replace('query(op,w).0}', 'let r=query(op,w).0;capture(op,w,r,&[]);r}')
    source=source.replace('v.truncate(n as usize);','v.truncate(n as usize);capture(op,w,n,&v);')
    bridge.write_text(source+'\n'+capture)
    folder=work/'replies'
    if folder.exists():shutil.rmtree(folder)
    folder.mkdir()
    os.environ['GROUP_HARVEST']=str(folder)
    totals=cargo('live_cases','contract-lower',extra=('--lib','group_cases'))
    reference={}
    for name in ['cases.tsv','plans.tsv']:
        for row in (here/name).read_text().splitlines():
            op,x,answer,data=row.split()
            reference[op,x]=(answer,data)
    seen=set()
    extra=set()
    for path in folder.glob('*.rows'):
        for row in path.read_text().splitlines():
            op,x,answer,data=row.split(' ')
            key=op,x
            if key in reference:
                assert reference[key]==(answer,data or '-'),key
                seen.add(key)
            else:
                extra.add(key)
    ops=sorted(set(int(k[0]) for k in seen))
    assert seen and not extra,extra
    print('Checked',len(seen),'replies from',len(ops),'operations, extra projections',len(extra))
    return dict(totals=totals,checked=len(seen),operations=ops,additional=len(extra))

result=check()
(library/'live.json').write_text(json.dumps(result,indent=2)+'\n')
