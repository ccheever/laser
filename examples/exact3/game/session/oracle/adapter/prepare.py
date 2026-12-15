"""Apply replacements in a private copy. Leave the reference and tests intact."""
from pathlib import Path
import shutil, sys

root, dest = map(Path, sys.argv[1:])
for tree in ['game','gpu','apple','android']:
    shutil.copytree(root/tree,dest/tree,symlinks=True)
shutil.copyfile(root/'rust-toolchain.toml',dest/'rust-toolchain.toml')
src=dest/'game/session/src'
def replace(file,old,new):
    path=src/file
    code=path.read_text()
    assert code.count(old)==1,old
    path.write_text(code.replace(old,new))

def module(name):
    path=src/(name+'.rs')
    code=path.read_text()
    path.write_text(Path('oracle/adapter',name+'.rs').read_text()+'\n'+code[code.index('#[cfg(test)]'):])

replace('lib.rs','mod clock;', 'use session_k::ffi;\nmod clock;')
module('clock')
shutil.copyfile('oracle/adapter/held.rs',src/'held.rs')
replace('lib.rs','let positive = |v: f32| v.is_finite() && v > 0.;\n        match positive(width) && positive(height) && positive(scale)',
        'match ffi::gs_size(width,height,scale).unwrap()')
replace('lib.rs','match self.seeded(Seed::Truncates) {\n            true => [size.width, size.height].map(|v| (v * scale) as u32),\n            false => view.size_pixels(),\n        }',
        'let _=view; [size.width,size.height].map(|v|ffi::gs_side(v,scale,self.seeded(Seed::Truncates)).unwrap())')
replace('lib.rs','pixels.iter().all(|p| (1..=MOST).contains(p))','ffi::gs_within(pixels[0],pixels[1]).unwrap()!=0')
# All other modules and private unit tests remain original.

def section(file,start,end,body):
    path=src/file
    code=path.read_text()
    a=code.index(start)
    b=code.index(end,a)
    path.write_text(code[:a]+body+code[b:])

section('settings.rs','const MAGIC:', '/// A bus volume','')
section('settings.rs','    pub fn set_volume','\n}\n\nimpl<V:',Path('oracle/adapter/settings.rs').read_text())
replace('lib.rs','use tape::contact;','')
shutil.copyfile('oracle/adapter/work.rs',src/'publications/work.rs')
section('deliver.rs','        let read = self.readers','        self.numbers.drain',"""
        self.first=crate::ffi::gs_first(self.first,self.next,&self.readers).unwrap();
        let cut=crate::ffi::gs_partition(&self.numbers,self.first).unwrap() as usize;
""")
section('deliver.rs','        let unowned = seeded!', '        Some(Unread',"""
        let plan=crate::ffi::gs_unread(&self.numbers,&self.readers,reader.index.try_into().unwrap(),
            self.first,Rc::ptr_eq(&reader.owner,&self.owner),seeded!(self, Seed::Unowned),
            seeded!(self, Seed::LostOnly)).unwrap();
        if plan.valid==0 {return None;}
        let(lost,entries,history)=(plan.lost,&self.held[plan.start as usize..],self.history);
""")
replace('deliver.rs','self.readers[reader.index] = self.next;',
        'assert!(crate::ffi::gs_ack(&mut self.readers,reader.index.try_into().unwrap(),self.next).unwrap());')
