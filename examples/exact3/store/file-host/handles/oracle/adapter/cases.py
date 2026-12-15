import itertools,random
h='src/native/handles.rs'
r='src/native/retire.rs'
rng=random.Random(0x3944)
p=itertools.product
edge=[0,1,2,31,32,33,2**32,2**63-1]
case('fh_descriptor_count',h,'2 + files as u64','files as u64',[(n,) for n in edge])
case('fh_descriptor_same',h,'(m.dev(), m.ino()) != kept','m.dev(),m.ino(),kept.0,kept.1',
    [(d,n,d^x,n^y) for d,n in ((0,0),(1,3),(2**64-1,2**32)) for x,y in p([0,1],repeat=2)],
    answer='(device,inode)==(saved_device,saved_inode)',replace='!CALL')
stop=extract(h,'                if self.handles.open.len() <= keep {','                let Some(e) = self.files.get_mut(&n)')
case('fh_descriptor',h,stop,'self.handles.open.len() as u64, keep as u64, used, self.handles.call, call',
    [(a,b,n,3,hot) for a,b in [(0,0),(1,0),(2,3),(32,31),(32,32),(33,32)] for n,hot in p([0,2,3,4,2**64-1],[False,True])],
    answer=stop.replace('self.handles.open.len()','held').replace('self.handles.call','start').replace('!= call','!= hot').replace('break;','return 0;').replace('continue;','return 1;')+'2',
    replace='                match CALL { 0=>break, 1=>continue, _=>{} }\n')
case('fh_first_use',h,'used <= self.handles.call','used,self.handles.call',p(edge,repeat=2),answer='used<=start')
consume=extract(h,'        while first < outs.len() && done >= outs[first].len()', '\n    }\n    Ok(())')
case('fh_gather_remaining',h,consume,'done as u64,outs[first].len() as u64',p(edge,repeat=2),
    answer='if done >= size {done - size} else {u64::MAX}',
    replace='''        while first < outs.len() {
            let remain = CALL;
            if remain == u64::MAX {break;}
            done=remain as usize;
            first+=1;
        }''')
# Run the original retire method against an observing name directory.
# The only replaced effects are the physical length, unlink and barriers.
support.append('''mod retirement {
use std::{io,path::{Path,PathBuf}};
struct Names;
mod exact_store_files {
    pub struct NativeNames;
    impl NativeNames {
        pub fn unlink(_: &mut super::Names,_:&std::path::PathBuf)->std::io::Result<()> { Ok(()) }
    }
}
struct Unlinked { names:Vec<(PathBuf,u64)> }
struct Volume { names:Names, unlinked:Unlinked, length:u64, fifth:bool, synced:bool, plan:u32 }
'''+extract(r,'pub(super) const FILES','/// The names unlinked')+
'''impl Volume {
    fn retired_length(&self,_:u32,_:&Path)->io::Result<u64>{Ok(self.length)}
    fn seeded_with(&self,tag:&str)->bool {match tag {"FifthUnlinked"=>self.fifth,"UnlinkSynced"=>self.synced,_=>unreachable!()}}
    fn carry_unlinked(&mut self)->io::Result<()> {
        self.plan |= if self.unlinked.names.last().unwrap().0==Path::new("next"){2}else{1};
        self.unlinked.names.clear();
        Ok(())
    }
'''+extract(r,'    pub(super) fn retire(', '    /// The length a retired')+
'''}
pub fn run(count:u64,held:u64,size:u64,fifth:bool,synced:bool)->u32 {
    let mut names=vec![(PathBuf::from("old"),0);count as usize];
    if count!=0 {names[0].1=held;}
    let mut v=Volume{names:Names,unlinked:Unlinked{names},length:size,fifth,synced,plan:0};
    v.retire(1,Path::new("next")).unwrap();
    v.plan
}
}''')
pre=extract(r,'        let files = self.unlinked.names.len() + 1;', '        exact_store_files::NativeNames::unlink')
cap=16<<20
inputs=[(n,x,y,f,t) for n,f,t in p(range(6),[False,True],[False,True]) for x,y in [(0,0),(0,cap),(0,cap+1),(1,cap-1),(1,cap),(cap,cap+1)] if n or x==0]
inputs+=[(1,1,2**64-2,True,False),(1,0,2**64-2,True,False)]
inputs+=[(rng.randint(1,5),rng.randrange(cap+1),rng.randrange(2*cap),False,False) for _ in range(32)]
case('fh_retire',r,pre,'self.unlinked.names.len() as u64, self.unlinked.names.iter().map(|u|u.1).sum(), length,self.seeded_with("FifthUnlinked"),self.seeded_with("UnlinkSynced")',inputs,
     answer='retirement::run(count,held,size,fifth,synced)',
     replace='        let plan=CALL;\n        if plan & 1 != 0 { self.carry_unlinked()?; }\n')
change(r,'if length > BYTES || self.seeded_with("UnlinkSynced") {','if plan & 2 != 0 {')
case('fh_retired_log',r,'l.allocated.max(l.physical)','l.allocated,l.physical',p(edge,repeat=2),
     answer='allocated.max(physical)')
