from overlay import *
def read(n):return Path('equivalence/oracle',n+'.rs').read_text()
modules,support=vectors('equivalence',plan,trees,custom)
modules['controls/mod.rs']+='\npub fn eq_record(){equivalent::record();}\n'
modules['controls/equivalent.rs']=read('input').replace('crate::lc_styles::pack','crate::pack')+read('reference')+read('record')
