"""Use original fragment traversal with preconverted f32 layout units."""
import os
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'contract/cli/src/bake'
layout=(src/'layout.rs').read_text()
session=(src/'mod.rs').read_text()
def function(text,start):
    tail=text[text.index(start):]
    return tail[:tail.index('\n}')+2]
frame=function(layout,'pub struct Frame')
walk=function(layout,'fn walk_fragments(')
read=session[session.index('    pub(crate) fn frame('):session.index('    pub(crate) fn preorder_ids(')]
Path('frame_methods.rs').write_text('#[derive(Default,Copy,Clone)]\n'+frame+'\n'+walk+'\nimpl Session {\n'+read+'}\n')
