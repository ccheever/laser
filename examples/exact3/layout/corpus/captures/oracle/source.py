from pathlib import Path
folder=Path('captures/oracle')

def read(name):
    return (folder/(name+'.rs')).read_text()

def support():
    g=Path('oracle/adapter/geometry.rs').read_text()
    return 'use crate::geometry::{Frame,Frames};\n'+g[g.index('fn flags'):g.index('pub type Frames')]+g[g.index('fn tape'):g.index('fn difference')]

modules={'captures.rs':read('header')}
