from pathlib import Path
import os,shutil

def install(crate,base):
    adapter=Path(__file__).parent
    os.environ['PW_BUILD']=str(base)
    src=crate/'src'
    shutil.copyfile(adapter/'build.rs',crate/'build.rs')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('#![forbid(unsafe_code)]',
        '#![deny(unsafe_code)]\n#[allow(unsafe_code)]\nmod bindings { include!(concat!(env!("PW_BUILD"),"/abi/writer.rs")); }\nuse bindings::ffi;'))
    path=src/'paged/load.rs'
    path.write_text(path.read_text().split('/// Admit `input`')[0]+(adapter/'load.rs').read_text())
    def replace(s,left,right,body):
        a=s.index(left)
        b=s.index(right,a+len(left))
        return s[:a]+body+s[b:]
    def read(name):return (adapter/(name+'.rs')).read_text()
    lib.write_text(lib.read_text()+'\n'+read('common'))
    page=src/'paged.rs'
    s='use crate::ffi;\n'+page.read_text()
    s=s.replace('opened: bool,','state:[u64;8],').replace('live: bool,','#[cfg(test)]').replace('    limit: usize,\n    ///','    ///')
    s=s.replace('!(1..=MAX_BATCH_BYTES).contains(&limit)','!ffi::pw_batch(limit as u64).unwrap()')
    s=s.replace('opened: false,','state:{let mut s=[0;8];ffi::pw_pages(&mut s,epoch,limit as u64).unwrap();s},')
    s=s.replace('live: false,','#[cfg(test)]').replace('            limit,\n','')
    s=s.replace('if limit > READ_LIMIT {','let after=ffi::pw_after(limit as u64).unwrap();if after==u32::MAX {').replace('after: limit.saturating_sub(1) as u32,','after,')
    s=s.replace('self.fence(&result);\n        self.live |= first && result.is_ok();','self.fence(&result,first);').replace('self.fence(&result);','self.fence(&result,false);')
    s=replace(s,'    fn fence<T>','fn head(seq:',read('paged'))
    page.write_text(s)
    path=src/'paged/serve.rs'
    s='use crate::ffi;\n'+path.read_text().replace('//!', '//')
    s=replace(s,'    open: Option','\n}', '    slots:[u64;3],payloads:[Option<CollectionWork<C>>;3],')
    s=replace(s,'    match work.op','\n}', '    crate::admit(&work.op,true)')
    s=replace(s,'    fn post(', '    fn close(', read('serve'))
    s=replace(s,'                open: None,','            }));','                slots:[0;3],payloads:[None,None,None],\n')
    path.write_text(s)
    worker=src/'worker.rs'
    s=replace(worker.read_text(),'        match op {','\n    }','        crate::admit(op,false)')
    worker.write_text(s)
    s=page.read_text().replace('if self.pages.is_none() {','if ffi::pw_access(self.pages.is_some(),false).unwrap()==1 {')
    s=s.replace('let pages = self\n            .pages','if ffi::pw_access(self.pages.is_some(),true).unwrap()==3 {return Err(Refused::Origin(OriginRefusal::RecoveryRequired));}\n        let pages = self\n            .pages')
    s=s.replace('.open(&self.path, self.epoch)', '.open(&self.path, ffi::pw_epoch(&self.state).unwrap())')
    page.write_text(s)
    path.write_text(path.read_text().replace('self.writer.epoch','ffi::pw_epoch(&self.writer.state).unwrap()').replace('partition, MAX_BATCH_BYTES','partition, ffi::pw_limit().unwrap() as usize'))
    s=worker.read_text().replace('use crate::{Answer','use crate::ffi;\nuse crate::{Answer')
    s=replace(s,'const RESTLESS:', '/// What a launch', '')
    s=replace(s,'        match kind {','\n    }','''        match ffi::pw_kind(kind as u32).unwrap(){
            0=>Self::Open,1=>Self::Edit,2=>Self::Read,_=>unreachable!()
        }''')
    s=s.replace('waiting: [Option<SlotKind>; SLOT_COUNT]', 'queue: [u32;12]').replace('waiting: [None; SLOT_COUNT]', 'queue: [0;12]')
    s=replace(s,'    fn occupied(', '\n}',read('slots'))
    s=s.replace('if !path.is_absolute()', 'if !ffi::pw_start(path.is_absolute()).unwrap()')
    s=replace(s,'            Ok(_) if !state.admitting', '                    state.place(kind, work);','''            Ok(kind) => match ffi::pw_inbox(&state.queue,state.admitting,kind as u32).unwrap(){
                3=>Refused::Ended,
                0=>{
''')
    s=s.replace('(SlotKind::Read, _) =>','1 =>').replace('(SlotKind::Request, _) =>','2 =>')
    s=s.replace('if state.ended {','if state.shutdown(false)==0 {',1)
    s=s.replace('if !matches!(state.close, Close::Idle) {','if state.shutdown(false)==2 {',1)
    s=s.replace('if state.ended {','if state.shutdown(true)==0 {')
    s=s.replace('if !matches!(state.close, Close::Idle) {','if state.shutdown(true)==1 {')
    s=s.replace('let waiting = waiting.into_iter().flatten().count();','').replace('waiting: waiting.into_iter().flatten().count(),','waiting,')
    s=s.replace('held + waiting','ffi::pw_discarded(held as u64,waiting as u64).unwrap() as usize')
    s=s.replace('held + note.waiting','ffi::pw_discarded(held as u64,note.waiting as u64).unwrap() as usize')
    s=s.replace('self.thread.is_none() && !state.ended && matches!(state.close, Close::Idle)','ffi::pw_drop(self.thread.is_none(),state.ended,!matches!(state.close,Close::Idle)).unwrap()')
    s=s.replace('thread.thread().id() != std::thread::current().id()', 'ffi::pw_join(false,thread.thread().id()==std::thread::current().id()).unwrap()')
    s=s.replace('let notification = match &mut state.close {\n            Close::Notify(_) => {','''let action=ffi::pw_terminal(terminal_wake,matches!(state.close,Close::Notify(_))).unwrap();
        let notification=match action {
            1=>{''').replace('else if terminal_wake {','else if action==2 {')
    s=s.replace('if rejected.is_none() {','if ffi::pw_report(rejected.is_some()).unwrap() {')
    s=s.replace('UNPUMPED, READY, Ordering::Release','UNPUMPED, ffi::pw_wake(UNPUMPED as u32,true).unwrap() as u8, Ordering::Release')
    s=s.replace('READY, UNPUMPED, Ordering::AcqRel','READY, ffi::pw_wake(READY as u32,false).unwrap() as u8, Ordering::AcqRel')
    s=s.replace('state.admitting = !state.stop;', 'state.admitting = ffi::pw_run(state.stop).unwrap();')
    s=replace(s,'        let (mut wait, mut owed)', '        // After the last unit',read('run'))
    s=s.replace('!s.occupied() && !s.stop','ffi::pw_park(s.stop,s.occupied(),false,false).unwrap()')
    s=s.replace('!s.stop && !s.next(first).is_some_and(|kind| writer.accepts(kind))','''let slot=s.next(first);
                    let accepts=!s.stop && slot.is_some_and(|k|writer.accepts(k));
                    ffi::pw_park(s.stop,slot.is_some(),accepts,true).unwrap()''')
    s=s.replace('state, REST, resting','state, Duration::from_millis(ffi::pw_rest().unwrap()), resting')
    s=s.replace('if state.stop {','if !ffi::pw_run(state.stop).unwrap() {')
    s=s.replace('if kind == SlotKind::Read {','if ffi::pw_release(kind as u32,true).unwrap()==0 {')
    s=s.replace('if kind != SlotKind::Read {','if ffi::pw_release(kind as u32,false).unwrap()==0 {')
    worker.write_text(s)
