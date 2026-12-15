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
    change('input.rs','struct Press(Player, #[data(owned)] String, Tick);',
           'struct Press(pub(crate) Player, #[data(owned)] pub(crate) String, Tick);')
    from skip import instrument, bindings
    abi=out/'abi/queue.rs'
    Path(str(abi)+'.probe').write_text(bindings(abi.read_text()))
    shutil.copyfile(q/'adapter/probe.rs',src/'queue_probe.rs')
    a=q/'adapter'
    with (src/'lib.rs').open('a') as f:
        f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod queue {
    #[link(name="queue",kind="static")]
    extern "C" {}
    #[cfg(not(debug_assertions))]
    include!(env!("QUEUE_ABI"));
    #[cfg(debug_assertions)]
    include!("queue_probe.rs");
    #[cfg(debug_assertions)]
    include!(concat!(env!("QUEUE_ABI"),".probe"));
}
''')
    (src/'sim/inputs.rs').write_text(instrument((a/'inputs.rs').read_text()))
    p=src/'input_recording.rs'
    tests=p.read_text()[p.read_text().index('#[cfg(test)]'):]
    p.write_text(instrument((a/'recording.rs').read_text())+'\n'+tests)
    p=src/'sim.rs'
    s=p.read_text()
    p.write_text(s[:s.index('type QueuedLog')] + '''type QueuedLog = Rc<Vec<([u8;20], InputEvent)>>;
#[cfg(debug_assertions)]
fn log_usage(log: &QueuedLog) -> (usize,usize) {
    let bytes=log.iter().fold(0,|total,(page,event)| {
        let size=data::encode(event).len().try_into().unwrap();
        crate::queue::gc_queue_pinned_charge(page,total,size).unwrap()
    });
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
    change('checkpoints.rs','Rc::make_mut(&mut self.state.queued_log).retain(|e| e.1 > through);','''Rc::make_mut(&mut self.state.queued_log).retain(|(page,_)| !crate::queue::gc_queue_trim(page,through.0,true).unwrap());''')
    change('checkpoints.rs','''Rc::make_mut(&mut self.trace.borrow_mut().log)
                .retain(|(_, tick, _)| tick.0 >= self.confirmed);''','''Rc::make_mut(&mut self.trace.borrow_mut().log).retain(|(page,_)| !crate::queue::gc_queue_trim(page,self.confirmed,false).unwrap());''')
    change('checkpoints.rs','trace.active && checkpoint.state.recording != trace.generation',
           '!crate::queue::gc_queue_may_restore(trace.active,trace.generation,checkpoint.state.recording).unwrap()')
else:
    raise ValueError(mode)
for path in (root/'game').rglob('*.rs'):
    if 'tests' in path.parts or path.name.endswith('_tests.rs'):
        assert path.read_bytes()==(stock/path.relative_to(root)).read_bytes()
