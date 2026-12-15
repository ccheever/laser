from overlay import *
def read(n):return Path('flex/oracle',n+'.rs').read_text()
modules,support=vectors('flex',plan,trees,custom)
modules['controls/mod.rs']+='''
pub fn draws(){scroll_flex::record_gutters();drawn::paragraphs();drawn_flex::containers();}
'''
for key,body in [('drawn','paragraphs'),('drawn_flex','containers')]:
    f='controls/'+key+'.rs'
    modules[f]=lambda s,old=modules[f],b=body:old(s)+'\n'+read(b)
