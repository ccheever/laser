import re,os
from pathlib import Path as P

def select(text,name):
    return re.search(r'(?ms)^(?:pub )?(?:fn|const|record) '+name+r'\b[^\n]*\n(?:\t[^\n]*\n)*',text)[0]

def schema():
    return '\n'.join(select(P('vendor/schema',file+'.lsrk').read_text(),name)
        for file,names in [('enums',['sc_physical','sc_preserves','sc_shown']),('text',['sc_initial','sc_paragraph'])]
        for name in names)

def deps():
    owner=P(os.environ.get('CE_HOME','..'))
    state=(owner/'state/state.lsrk').read_text()
    clock=(owner/'state/clock_arm.lsrk').read_text()
    common=P('vendor/schema/common.lsrk').read_text()
    return '\n'.join(['@export_abi\n'+select(state,'ce_state_points'),select(clock,'CE_STATE_MAX_CLOCK'),
                       *[select(common,n) for n in ('SC_NONE','SC_SHORT','sc_utf8')]])

if __name__=='__main__': P('support/schema.lsrk').write_text(schema())
