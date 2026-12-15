from families import *
import runpy

plan=runpy.run_path('replaced/oracle/domains.py')['plan']
trees=[
    ('cyclic_leaf','controls','let image = Node','root','cases',48),
    ('cyclic_minimum','controls','let leaf = Node','root','cases',24),
    ('cyclic_preferred','controls','let leaf = Node','root','cases',24),
    ('positioned_ratio','controls','let mut svg = Node','root','cases',48),
    ('svg_default','controls','let mut svg = Node','root','cases',64),
    ('replaced','controls','let mut image = Node','root','cases',159),
    ('replaced','inline_controls','let root = Node','root','cases',108),
    ('replaced','natural_controls','let mut image = Node','root','cases',75),
    ('ratio_controls','controls','let item = C::','root','cases',36),
    ('ratio_minimum','controls','let mut item = C::','root','cases',54),
]

def custom(m,s,record,native):
    if m in ('ratio_controls','ratio_minimum'):
        kind=8 if m=='ratio_controls' else 9
        if record:
            return s+f'''
pub(super) fn lc_trees_{kind}(){{
    for (i,c) in controls().into_iter().enumerate(){{
        let mut v=vec![];
        crate::control_tape(&c.root,&mut v);
        println!("{{}}",serde_json::json!(["tree",{kind},i,v]));
    }}
}}'''
        guard='if crate::skip("tree_'+str(kind)+'"){return vec![];}' if native else ''
        a=s.index(trees[kind][2])
        b=s.index('cases.push(Control',a)
        c=s.index('root:',b)
        d=s.index('job_root:',c)
        return (s[:a]+guard+s[b:c]+f'root: rebuilt({kind},cases.len() as u32),\n'+s[d:]+'\n'+Path('replaced/oracle/adapter.rs').read_text())
    s=replace_trees('replaced',trees,m,s,record,native)
    if m=='replaced' and not record:
        # A second template follows the first loop in each of these families.
        for kind,start in [(5,'let image = Node'),(6,'let image = Node')]:
            anchor=s.index(f'lc_replaced_tree({kind},')
            bridge=s[s.rindex('let mut tape=',0,anchor):s.index('cases.push(',anchor)]
            a=s.index(start,anchor)
            s=s[:a]+bridge+s[s.index('cases.push(',a):]
        a=s.index('let mut image = Node',s.index('fn inline_controls('))
        s=s[:a]+s[s.index('for lc_params',a):]
        # Preserve the label that originally followed the first inline tree.
        a=s.index('cases.push(',s.index('lc_replaced_tree(6,'))
        s=s[:a]+'let name=format!("{direction:?} {width}x{height} {limit:?} authored {authored}");\n'+s[a:]
    return s

def install(src,original):
    install_group(src,original,'replaced',plan,custom)
