"""Benchmarks using the same uninstrumented release harness as the joined frame."""
import os
from pathlib import Path


def compile_pair(work, stock, overlay, target, compile_frame, compare_frames, name, main):
    source=work/(name+'.rs')
    source.write_text(main)
    flags=os.environ['RUSTFLAGS']
    try:
        os.environ['RUSTFLAGS']=flags.removesuffix(' -L'+str(target/'rc-ffi'))
        compile_frame(stock,'ship_'+name,source)
    finally:
        os.environ['RUSTFLAGS']=flags
    compile_frame(overlay,'joined_'+name,source)
    print('Interface benchmark',name,flush=True)
    compare_frames('ship_'+name,'joined_'+name)


def deadline(template):
    # Announce a deadline on every frame, count actual until calls and
    # ensure no earlier branch bypassed the callback. Time a full frame.
    return template.replace('struct Shadow;',"""use exact_game_core::Tick;
use std::{cell::Cell,rc::Rc};
struct Shadow(Rc<Cell<u32>>);""").replace('r.name("shadowed");','r.name("shadowed"); r.deadline();').replace(
    '    fn fit(','''    fn until(&self,_:ViewId)->Option<Tick>{
        self.0.set(self.0.get()+1);
        Some(Tick(1))
    }
    fn fit(''').replace('renderer.add(Shadow);','''let counter=Rc::new(Cell::new(0));
    renderer.add(Shadow(counter.clone()));''').replace(
    '        renderer.frame_lit_scheduled', '''        assert!(renderer.wants_frame(&sim,&view));
        renderer.frame_lit_scheduled''').replace('    println!(','''    assert_eq!(counter.get(),1011);
    println!(''')
