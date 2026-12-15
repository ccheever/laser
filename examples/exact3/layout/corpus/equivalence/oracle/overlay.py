from families import *
import runpy

plan=runpy.run_path('equivalence/oracle/domains.py')['plan']
trees=[
    ('every_solver','positioned','let mut svg = Node','root','cases',60),
    ('every_solver','fit','let width = u16::try_from','node','cases',20),
    ('every_solver','offer_change','let item = Node','root','cases',20),
    ('every_solver','cyclic','let leaf = Node','root','cases',36),
]

def custom(m,s,record,native):

    return replace_trees('equivalence',trees,m,s,record,native)

def install(src,original):
    install_group(src,original,'equivalence',plan,custom)
    wire(src,original)
def forward(source):
    s=source[source.index('pub(super) fn check('):source.index('fn any(')]
    s=s.replace('!has_percentage(document)','structure(document)[0]==0')
    a=s.index('            if fixed_or_unrooted')
    b=s.index('            let mut mirrored',a)
    s=s[:a]+'''            let plan=structure(document);
            if plan[2]==0{return None;}
            let mirrored_text=plan[3]!=0;
'''+s[b:]
    a=s.index('            let mut compared')
    b=s.index('            for (index, own_text_only',a)
    s=s[:a]+'''            let compared=plan[4..].chunks_exact(5).enumerate()
                .filter(|(_,v)|v[2]!=0).map(|(i,v)|(i,v[3]!=0,v[4]!=0));
'''+s[b:]
    for axis in ('axis','a.rect[2]'):
        s=s.replace(axis+' - r[0] - r[2]',f'crate::lc::lc_eq_flip({axis},r[0],r[2]).unwrap()')
    return s+'\n'+Path('equivalence/oracle/input.rs').read_text()+'\n'+Path('equivalence/oracle/adapter.rs').read_text()


def wire(src,original):
    p=src/'lc_styles.rs'
    p.write_text(p.read_text().replace('\nfn pack(p:', '\npub(crate) fn pack(p:'))
    rel='controls/equivalent.rs'
    s=(original/rel).read_text()
    (src/rel).write_text(s[:s.index('pub(super) fn check(')]+forward(s))
