from pathlib import Path
import sys
src=Path(sys.argv[1])
adapter=src/'adapter'
root=Path('faults/src')
def load(path):return path.read_text()
def between(t,x,y):return t[t.index(x):t.index(y,t.index(x))]
crash=load(adapter/'crash.rs')
(root/'crash.rs').write_text(crash)
ops=between(load(root/'native.rs'),'#[derive(Clone, Debug)]','\n/// A directory')
encoder=load(src/'cuts.rs').split('    pub fn images')[0]
encoder=encoder[encoder.index('use std::'):].replace('Oracle, Vec','std::cell::Cell<[u32;2]>, Vec')
encoder='\n'.join(x for x in encoder.splitlines() if 'self.0.' not in x)
(root/'native.rs').write_text(ops+encoder+'\n'+load(adapter/'native.rs')+between(crash,'fn num(','fn image('))
(root/'explorer.rs').write_text(
 load(adapter/'visit.rs')+'\n'+load(adapter/'script.rs')+
 '\nimpl Prefixes {\n'+load(adapter/'prefix.rs')+'\n}\n'+between(crash,'fn num(','fn image('))
lib=load(root/'lib.rs')
lib=lib[:lib.index('struct Random(')]+lib[lib.index('mod native;'):]
start=lib.index('self.exhaustive_points =')
stop=lib.index('\n        self\n',start)
(root/'lib.rs').write_text(lib[:start]+'''
 let mut parts=Vec::new();
 for c in [self.script,self.recovery]{
  for (points,states) in [c.exhaustive,c.sampled]{parts.extend([points as u64,states as u64]);}
 }
 let mut totals=[0;4];
 assert!(kcuts::sf_report(&parts,&mut totals).unwrap());
 [self.exhaustive_points,self.exhaustive_states,self.sampled_points,self.sampled_states]=totals.map(|x|x as usize);
'''+lib[stop:])
disk=load(root/'disk.rs')
types=disk[:disk.index('impl Op {')]+between(disk,'#[derive(Clone, Debug, Eq, PartialEq)]\npub struct Crash','#[derive(Default)]\nstruct Disk')
(root/'disk.rs').write_text(types+load(adapter/'disk.rs')+between(crash,'fn num(','fn image('))
native=root/'native.rs'
s=native.read_text()
s=s.replace('!matches!(self, Self::Read(_) | Self::Exists(_) | Self::Claim(_))','''{
 use NativeOp::*;
 let tag=match self{
 Create(..)=>5, Write(..)=>6, Truncate(..)=>7, Sync(..)=>8,
 Rename(..)=>9, Unlink(..)=>10, Mkdir(..)=>11, Rmdir(..)=>12,
 Directory(..)=>13, Read(..)=>14, Exists(..)=>15, Claim(..)=>16
 };
 kcuts::sf_changes(tag).unwrap()
}''')
native.write_text(s)
path=root/'lib.rs'
lib=path.read_text()
assert lib.count('f.write_str(&self.line)')==1
path.write_text(lib.replace('f.write_str(&self.line)', '''
        let mut dst = vec![0; self.line.len()];
        if !kcuts::sf_display(self.line.as_bytes(), &mut dst).unwrap() {
            return Err(std::fmt::Error);
        }
        f.write_str(std::str::from_utf8(&dst).unwrap())''')+load(adapter/'limits.rs'))
