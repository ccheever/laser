from families import *
import runpy

plan=runpy.run_path('flex/oracle/domains.py')['plan']
trees=[
    ('overflow_projection','cases','let mut child =','root','cases',48),
    ('scroll_measure','controls','let scroller =','root','cases',64),
    ('flex_column_ratio','fit_controls','let width = font','node','cases',24),
]

def custom(m,s,record,native):

    if m=='scroll_flex':
        if record:
            old=(SRC/'controls/scroll_flex.rs').read_text()
            original=old[old.index('fn controls('):old.index('#[test]')].replace('fn controls(', 'fn original_controls(')
            return s+'\n'+original+'''
pub(super) fn record_gutters(){
    for (i,(name,node)) in original_controls().into_iter().enumerate(){
        let mut v=vec![]; crate::ordered(&node,0,&mut v);
        println!("{}",serde_json::json!(["gutter",i,name,v]));
    }
}
'''
        a=s.index('{',s.index('fn controls('))
        b=s.index('\n}',a)
        guard='''
        if crate::skip("scroll") || crate::skip("sizing") {return vec![];}
        let mut family=[0u8;64];
        let n=crate::lc::lc_flex_gutter_family(&mut family).unwrap();
        assert_eq!(&family[..n as usize], FAMILY.as_bytes());
        ''' if native else ''
        return s[:a+1]+guard+Path('flex/oracle/gutter.rs').read_text()+s[b:]
    if not record and m=='drawn_flex':
        return s[:s.index('fn edge(')]+Path('flex/oracle/adapter.rs').read_text()+s[s.index('#[test]'):]
    if not record and m=='drawn':
        return s[:s.index('fn node(')]+Path('flex/oracle/paragraph_adapter.rs').read_text()+s[s.index('fn observe('):]
    return replace_trees('flex',trees,m,s,record,native)

def install(src,original):
    path=src/'lc_generator.rs'
    path.write_text(path.read_text().replace('\nfn unpack(key:', '\npub(crate) fn unpack(key:'))
    install_group(src,original,'flex',plan,custom)
