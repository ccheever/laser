from families import *
import runpy

plan=runpy.run_path('columns/oracle/domains.py')['plan']
trees=[
    ('column_short','cases','let content =','root','rows',56),
    ('column_overflow','empty_boxes','let mut scroller =','scroller','cases',16),
    ('columns','sizing','let mut node =','node','rows',72),
    ('columns','balancing','let mut node =','node','rows',30),
    ('columns','boundaries','let mut children =','node','rows',18),
    ('columns','auto_size','let mut node =','node','rows',16),
    ('columns','avoid_inside','let node =','node','rows',16),
    ('column_nested','nested','let mut inner =','node','rows',40),
    ('column_row_height','empty_block_edges','let child =','root','cases',24),
    ('fragment_baseline','cases','let text =','root','cases',12),
]

def custom(m,s,record,native):

    # Omitting the complete overflow sweep also removes a prerequisite
    # for two derived rows. Cut off its final row to keep the derivation
    # runnable and test equality of the actual results.
    if native and m=='column_overflow':
        s=s.replace('if crate::skip("overflow")','if index==47 && crate::skip("overflow")')
    if m=='column_intrinsic' and not record:
        # The exceptional choices consume two prebuilt nodes. Preserve the
        # original one-time construction across every row in that sweep.
        at=s.index('for lc_params in ',s.index('let image = Node'))
        start=s.index('([',s.index('let (name, child, prop, width)',at))
        end=s.index(').into_iter().nth(',start)
        s=s[:at]+'let choices='+s[start+1:end]+';\n'+s[at:start]+'(choices.clone()'+s[end:]
    return replace_trees('columns',trees,m,s,record,native)

def install(src,original):
    install_group(src,original,'columns',plan,custom)
