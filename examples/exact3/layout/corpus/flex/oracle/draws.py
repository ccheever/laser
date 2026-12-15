from group import *
import gzip


def compare_draws():
    def read(name): return Path('flex/oracle',name+'.rs').read_text()
    def expose(s):
        return s.replace('mod drawn;', 'pub mod drawn;').replace('mod drawn_flex;', 'pub mod drawn_flex;')
    mods={'controls/mod.rs':expose,
        'controls/drawn.rs':read('paragraph_adapter').replace('fn document(', 'fn k_document(')+'''
pub fn compare(code:&str,w:u16,m:usize,r:bool,skip:bool)->usize{
    let a=crate::outcome(||document(code,w,m,r));
    let b=crate::outcome(||if skip{Node::default()}else{k_document(code,w,m,r)});
    assert_eq!(a,b,"draw mismatch {code:?} {w} {m} {r}");
    match a{
        Ok(_)=>0,
        Err(s) if s.contains("Option::unwrap")=>1,
        Err(s) if s.contains("assertion")=>2,
        Err(s) if s.contains("index out of bounds")=>3,
        _=>unreachable!(),
    }
}
pub fn stored(s:&str,skip:bool){
    let (code,w,m,r):(String,_,_,_)=serde_json::from_str(s).unwrap();
    assert_eq!(compare(&code,w,m,r,skip),0);
}
''',
        'controls/drawn_flex.rs':read('adapter').replace('fn document(', 'fn k_document(').replace('fn edge(', 'fn k_edge(')+'''
pub fn stored(s:&str,wide:bool,skip:bool){
    if wide{
        let v:Edge=serde_json::from_str(s).unwrap();
        assert_eq!(edge(v.clone()),if skip{C::div()}else{k_edge(v)},"draw mismatch {s}");
    }else{
        let v:Draw=serde_json::from_str(s).unwrap();
        assert_eq!(document(v.clone()),if skip{C::div()}else{k_document(v)},"draw mismatch {s}");
    }
}
pub fn bounds(){
    for i in [4usize,7,usize::MAX,1usize<<32] {
        let e=(i,0,vec![]);
        assert_eq!(crate::outcome(||edge(e.clone())),crate::outcome(||k_edge(e.clone())),"draw mismatch");
        for (d,w,j,a) in [(i,0,0,0),(0,i,0,0),(0,0,i,0),(0,0,0,i)]{
            let v=(d,w,255,0,0,0,0,j,a,vec![]);
            assert_eq!(crate::outcome(||document(v.clone())),crate::outcome(||k_document(v.clone())),"draw mismatch");
        }
    }
}
'''}
    bridge=Path('generator/oracle/adapter.rs').read_text().split('pub fn generate(')[0]
    body='mod lc {include!(concat!(env!("LC_LIB"),"/flex.rs"));}\nmod lc_generator {'+bridge.replace(
        'lc_gen as k,','').replace('fn read(row:', 'pub(crate) fn read(row:').replace(
        'fn unpack(key:', 'pub(crate) fn unpack(key:')+'}\n'+read('probe')
    exe=compile_oracle('flex_draws',body,mods,['flex'])
    path=OUT/'draws.jsonl'
    with path.open('w') as out:
        for f in sorted((SRC.parent/'data').glob('drawn-*.jsonl.gz')):
            for line in gzip.open(f):
                v=json.loads(line)['c']
                print({4:'p',3:'e',10:'f'}[len(v)]+json.dumps(v),file=out)
    report=json.loads(run(exe,path))
    a,b,c=report['stored']
    assert a==29125 and b+c==19408 and min(b,c)>0,report
    counts=report['generated_success_underflow_unclosed_mode']
    assert sum(counts)==1_000_000 and min(counts)>0
    report['bypass_refused']=[]
    for bypass in ('para','edge','draw'):
        assert b'draw mismatch' in run(exe,path,bypass,failure=True)
        report['bypass_refused'].append(bypass)
    return report
