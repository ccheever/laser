"""Exercise the pinned private decision bodies outside their plan and file effects."""
import json,re,shutil

def decisions(rust):
    src=(rust/'contract/cli/src/reach.rs').read_text()
    checks=src[src.index('        let destroys ='):src.index('        let mut face = face.clone();')]
    items=src[src.index('        let id = item['):src.index('            return Err(format!("`purchases.catalog`: {file}: each item')]
    pub=(rust/'contract/cli/src/publication.rs').read_text()
    definition=pub[pub.index('#[derive(Serialize, Deserialize)]'):pub.index('struct Transaction {')]
    return 'use serde::{Serialize,Deserialize}; use std::path::PathBuf;\n'+definition+'''
const DOORS:[&str;3]=["apple","android","web"];
fn check_face(name:&str,signature:&Value,face:&Value,entities:&Value)->Result<String,(&'static str,String)>{
    let kinds=entities.as_object();
''' + checks + '''
    Ok(json!(doors).to_string())
}
fn check_catalog(items:&Value)->i64 {
    let Some(list)=items.as_array() else {return -2};
    let mut ids=BTreeSet::new();
    let mut at=1i64;
    for item in list {
''' + items + '''
            return at;
        }
        at+=item.to_string().len() as i64+1;
    }
    0
}
'''

def generated(root,tree,rust,work,target,run,results):
    ex=tree/'contract/cli/examples'
    cases=ex/'cases'
    cases.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(root/'oracle/generated.rs',ex/'generated.rs')
    shutil.copyfile(work/'abi/publisher.rs',cases/'abi.rs')
    (cases/'decisions.rs').write_text(decisions(rust))
    try:
        run(2,'generated_build',['cargo','rustc','--offline','--locked','-p','contract','--example','generated','--','-C','opt-level=3','-L','native='+str(work),'-l','static=publisher'],tree)
        text=run(2,'generated',[target/'debug/examples/generated'])
        print(text)
        counts,bad=map(json.loads,re.search(r'generated (\[.*?\]) refused_or_skipped (\[.*?\])',text).groups())
        assert min(counts)>=1000000 and all(0<b<n for n,b in zip(counts,bad))
        names=('catalog','face','substitute','journal','owned','decode','lock_index','surface_plan','manifest_steps','lock_insert','tool_lookup')
        results['rungs']['2'][-1].update(seed='291f27c5',counts=dict(zip(names,counts)),refused_or_skipped=dict(zip(names,bad)))
    finally:
        for path in (ex/'generated.rs',cases/'decisions.rs',cases/'abi.rs'):
            path.unlink(missing_ok=True)
