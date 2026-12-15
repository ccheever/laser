from families import *
import runpy

plan=runpy.run_path('flex/oracle/domains.py')['plan']
trees=[
    ('overflow_projection','cases','let mut child =','root','cases',48),
    ('scroll_measure','controls','let scroller =','root','cases',64),
    ('flex_column_ratio','fit_controls','let width = font','node','cases',24),
]

def custom(m,s,record,native):

    if not record and m=='drawn_flex':
        return s[:s.index('fn edge(')]+Path('flex/oracle/adapter.rs').read_text()+s[s.index('#[test]'):]
    if not record and m=='drawn':
        return s[:s.index('fn node(')]+Path('flex/oracle/paragraph_adapter.rs').read_text()+s[s.index('fn observe('):]
    return replace_trees('flex',trees,m,s,record,native)

def install(src,original):
    path=src/'lc_generator.rs'
    path.write_text(path.read_text().replace('\nfn unpack(key:', '\npub(crate) fn unpack(key:'))
    install_group(src,original,'flex',plan,custom)
