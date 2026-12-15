"""Install observer or forwarding adapter only into a new scratch tree."""
import os, shutil, sys
from pathlib import Path
out=Path(os.environ['TMPDIR'])
q=Path(os.environ['Q'])/'oracle'
stock=Path(os.environ['RUST_TREE'])
mode=sys.argv[1]
root=out/mode
shutil.copytree(stock,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=root/'game/core/src'
def change(name, old, new):
    p=src/name
    s=p.read_text()
    assert s.count(old)==1,old
    p.write_text(s.replace(old,new))
for field in ('presses: Vec<Press>,','queue: Vec<InputEvent>,'):
    change('input.rs','    '+field+'\n','    pub(crate) '+field+'\n')
if mode=='harvest':
    change('sim/inputs.rs','pub fn input(', 'fn reference_input(')
    with (src/'sim/inputs.rs').open('a') as f:
        f.write((q/'harvest.rs').read_text())
elif mode=='adapter':
    from skip import instrument
    a=q/'adapter'
    with (src/'lib.rs').open('a') as f:
        f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod queue {
    #[link(name="queue",kind="static")]
    extern "C" {}
    include!(env!("QUEUE_ABI"));
    #[cfg(debug_assertions)]
    pub(crate) fn skip(name:&str)->bool {
        thread_local! { static FAULT:Option<String>=std::env::var("GC_QUEUE_SKIP").ok(); }
        let drop=FAULT.with(|f| f.as_deref()==Some(name));
        if drop {eprintln!("bypassed {name}");}
        drop
    }
}
''')
    (src/'sim/inputs.rs').write_text(instrument((a/'inputs.rs').read_text()))
    p=src/'input_recording.rs'
    tests=p.read_text()[p.read_text().index('#[cfg(test)]'):]
    p.write_text(instrument((a/'recording.rs').read_text())+'\n'+tests)
    p=src/'sim.rs'
    s=p.read_text()
    p.write_text(s[:s.index('type QueuedLog')] + '''type QueuedLog = Rc<Vec<Vec<u8>>>;
#[cfg(debug_assertions)]
fn log_usage(log: &QueuedLog) -> (usize,usize) {
    let bytes=log.iter().fold(0,|total,page|crate::queue::gc_queue_charge(page,total).unwrap());
    (log.len(), usize::try_from(bytes).unwrap())
}
#[derive(Default)]
struct Trace {
    live: crate::queue::GcQueueOwner,
    log: QueuedLog,
}
impl std::ops::Deref for Trace {
    type Target=crate::queue::GcQueueOwner;
    fn deref(&self)->&Self::Target {&self.live}
}
''' + s[s.index('#[path = "input_recording.rs"]'):])
    change('checkpoints.rs','    recording: usize,','    recording: u64,')
    change('checkpoints.rs','Rc::make_mut(&mut self.state.queued_log).retain(|e| e.1 > through);','''Rc::make_mut(&mut self.state.queued_log).retain(|page| !crate::queue::gc_queue_trim(page,through.0,true).unwrap());''')
    change('checkpoints.rs','''Rc::make_mut(&mut self.trace.borrow_mut().log)
                .retain(|(_, tick, _)| tick.0 >= self.confirmed);''','''Rc::make_mut(&mut self.trace.borrow_mut().log).retain(|page| !crate::queue::gc_queue_trim(page,self.confirmed,false).unwrap());''')
    change('checkpoints.rs','trace.active && checkpoint.state.recording != trace.generation',
           '!crate::queue::gc_queue_may_restore(trace.active,trace.generation,checkpoint.state.recording).unwrap()')
else:
    raise ValueError(mode)
for path in (root/'game').rglob('*.rs'):
    if 'tests' in path.parts or path.name.endswith('_tests.rs'):
        assert path.read_bytes()==(stock/path.relative_to(root)).read_bytes()
