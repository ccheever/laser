"""Run the unchanged native examples against recording dependency interfaces."""
from pathlib import Path
import re

def wharf(src):
    view=(src.parents[1]/'fixtures/wharf/src/view.rs').read_text()
    picture=view[view.index('pub const PICTURE:'):].split('};',1)[0]+'};'
    path=src.parent/'examples/support/wharf_keys.rs'
    return """
mod exact_game_wharf {pub struct Size{pub width:f32,pub height:f32}
"""+picture+"""
}
mod exact_game_core {pub struct Player(pub u8);}
mod exact_game_native {
    pub struct Bindings(usize);
    impl Bindings{
        pub fn new()->Self{Self(0)}
        pub fn bind_action(&mut self,p:super::exact_game_core::Player,a:&str,k:&str)->Result<(),()>{
            println!("bind {} {} {a} {k}",self.0,p.0);
            self.0+=1;
            Ok(())
        }
    }
}
"""+path.read_text().split('\n',1)[1]+"""
fn main(){
    bindings();
    println!("picture {} {}",SIZE[0],SIZE[1]);
}
"""

def key_adapter():
    source=Path('wharf.lsrk').read_text()
    text=Path('oracle/adapter/wharf.rs').read_text()
    for dim in ('WIDTH','HEIGHT'):
        number=re.search(r'(?m)^const GN_WHARF_'+dim+r': u32=(\d+)$',source)[1]
        text=text.replace(dim,number+'.0')
    return text

def bundle(src):
    # Use the original functions with a deterministic I/O error message.
    raw=(src.parent/'examples/support/bundle.rs').read_text()
    raw=raw[raw.index('use std::path::Path;'):]
    return raw.replace('std::env::current_exe()', 'executable()').replace('std::fs::read(path)', 'load(path)')+Path('oracle/bundle.rs').read_text()

def launch(src):
    drift=(src.parents[1]/'fixtures/drift/src/lib.rs').read_text()
    seed=re.search(r'pub const SEED: u64 = [^;]+;',drift)[0]
    bodies=[]
    for index,path in enumerate(('drift','wharf','lantern-field','support/drift_baked','support/wharf_baked')):
        raw=(src.parent/'examples'/(path+'.rs')).read_text()
        body=raw[min(p for p in (raw.find('fn producers('),raw.find('pub fn main('),raw.find('fn main(')) if p>=0):]
        body=body.replace('pub fn main(', 'fn main(').replace('fn main(', 'pub(super) fn main(')
        body=body.replace('Options<WharfGame>','Options')
        bodies.append('mod e'+str(index)+' { use super::*;\n'+body+'}\n')
    return Path('oracle/launch.rs').read_text().replace('// SEED',seed).replace('// BODIES',''.join(bodies))

def gates(src):
    root=src.parent/'examples'
    items=[]
    for i,app in enumerate(['drift-metal','drift-vulkan','wharf-metal','wharf-vulkan','live-atlas']):
        source=(root/(app+'.rs')).read_text()
        system=re.search(r'#\[cfg\(not\(target_os = "(\w+)"\)\)\]',source)[1]
        words=re.search(r'eprintln!\(("[^"]+")\)',source)[1]
        items.append(f'({i},"{system}",{words})')
    return Path('oracle/gates.rs').read_text().replace('// ITEMS',','.join(items)).replace('// EDITOR',
        source[source.index('    let shaders ='):].split('\n}')[0].replace('std::env::args()', 'args.into_iter()'))
