import toolchain
from pathlib import Path
import os
folder=Path('ledger/oracle')
def read(name): return (folder/(name+'.rs')).read_text()
rust=Path(os.environ['RUST_TREE'])/'layout/corpus/src'
pack=Path('styles/oracle/pack.rs').read_text()
# Preserve the actual argument patterns, validation closures and precedence.
# Stop at the effects. A dry command must never rewrite a reference ledger.
def dry():
    s=(rust/'main.rs').read_text()
    s=s[s.index('fn run('):s.index('fn main(')]
    s=s.replace('fn run(args: &[String]) -> Result<(), String>', 'fn plan(args: &[String],unwind:bool) -> Result<(i32,u64), String>').replace('cfg!(panic = "unwind")','unwind')
    s=s[:s.index('    let each =')]+'''    let id=|c| ranges::CORPORA.iter().position(|x|*x==c).unwrap() as u64;
'''+s[s.index('    match args.as_slice()'):]
    expressions=['Ok((1,u64::MAX))','Ok((1,id(ranges::selected(family)?)))','Ok((2,u64::MAX))',
        'engine().map(|()|(3,u64::MAX))','engine().map(|()|(4,u64::MAX))',
        'engine().and_then(|()|Ok((4,id(ranges::selected(family)?))))',
        'engine().and_then(|()|Ok((5,seed_number(seed)?)))','engine().and_then(|()|Ok((6,seed_number(seed)?)))',
        'engine().map(|()|(7,u64::MAX))','engine().and_then(|()|Ok((7,id(ranges::selected(family)?))))']
    lines=[line.split(' => ')[0] for line in s.splitlines() if line.startswith('        ["')]
    assert len(lines)==len(expressions)
    return s[:s.index('        ["')]+'\n'.join(line+' => '+expr+',' for line,expr in zip(lines,expressions))+'\n'+s[s.index('        _ => Err'):]
def representatives(s):
    a=s.index('        let fields: Vec<_> = line.split')
    b=s.index('        let result = (||',a)
    i=s.index('            if frames != engine')
    j=s.index('        })();',i)
    verify=s[i:j]
    verify=verify[:verify.index('            let recomputed')]+verify[verify.index('            if recomputed'):]
    return s+"""
pub fn fields(line:&str)->Result<[&str;8],String>{
"""+s[a:b]+"""Ok(fields.try_into().unwrap())
}
pub fn verdict(engine:&str,frames:&str,difference:&str,text:Option<String>,key:&str,recomputed:&str)->Result<(),String>{
"""+verify+'}\n'
import runpy
bridge=runpy.run_path('ledger/oracle/score_source.py')['bridge']
tape=bridge().split('use crate::')[0]+'use geometry::{Difference,Frame,Frames};'
modules={'ledger.rs':read('record')+read('score_cases')+read('summary_cases'),'representatives.rs':lambda s:representatives(s)+read('html_cases')}
support=tape+pack+'\n'+dry()

def candidates(s):
    i=s.index('        if node.children.len() > 1 {',s.index('fn collect_candidates'))
    j=s.index('\n    }\n    let current = score',i)
    return s[:i]+'''        for op in choices(node,target){
            edit(&|n| apply(n,op));
        }'''+s[j:]+'\n'+read('edits')

def probe(s):
    i=s.index('fn collect_candidates(')
    j=s.index('\n}',i)+2
    added=candidates(s[i:j].replace('fn collect_candidates','fn collect_candidates'))
    added=added.replace('fn collect_candidates','fn from_k').replace('alignment_in_scope(node, parent)','scope_from_k(node, parent)')
    return s+'\n'+added+'\n'+read('candidate_probe')

native_modules={**modules,'representatives.rs':lambda s:representatives(s)+read('html_cases').split('pub fn documents')[0],'ledger.rs':read('record'),'reduce.rs':probe}

def cluster_rows(s):
    i=s.index('    let differing: BTreeMap',s.index('pub fn verify_clusters('))
    j=s.index('\n}',i)+2
    return s+'\npub fn cluster_rows(ledger:&str,body:&str)->Result<(),String>{\n'+s[i:j]+'\n'
modules['reduce.rs']=lambda s:cluster_rows(s)+read('bind_cases')
native_modules['reduce.rs']=lambda s:cluster_rows(probe(s))
