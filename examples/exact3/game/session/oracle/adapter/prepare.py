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

section('lib.rs','    fn advance_by(', '    /// What `f` reads',Path('oracle/adapter/advance.rs').read_text())
section('hosted/native.rs','    fn advance_by_timed(', '    fn sync_timed(','''
    fn advance_by_timed(&mut self,n:u64)->Result<u64,Refusal>{self.run_steps(n,Some((Self::sync_timed,Self::taped_timed)))}
''')
for method in ['sync_timed','taped_timed']:
    replace('hosted/native.rs','    fn '+method+'(', '    pub(crate) fn '+method+'(')
section('live.rs','            #[cfg(not(all(target_arch = "wasm32"', '            let draw = s.wanting();','''
            s.clock.fault();
            let d=crate::ffi::gs_live_due(&mut s.clock.state,now,s.staged,s.arriving,false).unwrap();
            if d.request==10 {return Err(reload::staged_advance_refused());}
            let (ticks,phase)=(d.ticks,f32::from_bits(d.phase));
            if d.request!=0 {s.advance_by(ticks)?;}
''')
section('live.rs','            if s.arriving {','        })\n    }','''
            s.clock.fault();
            let d=crate::ffi::gs_live_due(&mut s.clock.state,now,s.staged,s.arriving,true).unwrap();
            if d.request==1 {s.advance_by(0)?;}
            Ok((d.ticks,f32::from_bits(d.phase),d.request==1))
''')
replace('hosted/native.rs','use crate::{devices, panicked,','use crate::{panicked,')
section('devices.rs','fn units(', 'crate::refusal::refusals!', '''
fn units(points:f64,away:bool)->i32{crate::ffi::gs_units(points.to_bits(),away).unwrap()}
''')
section('devices.rs','        match event {\n            Pad::Joined(_) if joined', '        self.device(DeviceEvent::Pad(index, event))','''
        let tag=match event {Pad::Joined(_)=>1, Pad::Left=>2,_=>3};
        match crate::ffi::gs_host_pad(joined,tag).unwrap(){
            0=>return Ok(()),
            2=>self.device(DeviceEvent::Pad(index, Pad::Joined(Player(0))))?,
            1=>(),
            _=>unreachable!()
        }
''')
section('devices/data.rs','        let value = match axis {','        Self::Axis(axis, value)', '''
        let vertical=matches!(axis,GamepadAxis::LeftY|GamepadAxis::RightY);
        let value=f32::from_bits(crate::ffi::gs_pad_standard_axis(vertical,value.to_bits()).unwrap());
''')
section('devices/data.rs','pub(super) fn check(', '/// The digest',Path('oracle/adapter/resume.rs').read_text())
section('devices/travel.rs','#[derive(Default, Clone)]','#[derive(Default)]',Path('oracle/adapter/travel.rs').read_text())
replace('devices/travel.rs','delta.iter().all(|v| v.abs() <= (1u64 << 53) as f64)','crate::ffi::gs_travel_valid(delta[0],delta[1]).unwrap()')
