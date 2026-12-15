from overlay import *
def read(n):return Path('position/oracle',n+'.rs').read_text()
modules,support=vectors('position',plan,trees,custom)
modules['controls/mod.rs']+='\npub fn patterns(){place_space::lc_patterns();}\n'
old=modules['controls/place_space.rs']
modules['controls/place_space.rs']=lambda s: old(s)+'\n'+read('patterns')
