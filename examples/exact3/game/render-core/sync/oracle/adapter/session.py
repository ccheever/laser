"""The Rust guard owns the dynamic callbacks. K owns the reservation and generations."""
from pathlib import Path
import runpy


def install(src):
    runpy.run_path(str(Path(__file__).parents[1]/'session.py'))['install'](src)

    def change(old, new):
        text = path.read_text()
        assert text.count(old)==1,old
        path.write_text(text.replace(old,new))

    path = src/'renderer.rs'
    change('pub(crate) struct Seat {','pub(crate) struct Seat {\n    ticket: u64,')
    change('pub struct Renderer {','pub struct Renderer {\n    session: sync_host::host::Session,')
    change('            plain,\n            identity,','''            session: {
                let mut session=sync_host::host::Session::new(1).unwrap();
                session.create(0).unwrap();
                session
            },
            plain,
            identity,''')
    change('assert!(self.post.is_none(), "add one post producer to the renderer");','''let actions=self.session.post(0,hooks.filter.is_some(),hooks.scheduled.is_some()).unwrap();
            assert!(actions!=0,"add one post producer to the renderer");''')
    change('if hooks.filter.is_some() {','if actions&1!=0 {')
    change('if hooks.mips || self.layers.is_none() {','if self.session.layer(0,hooks.mips).unwrap() {')

    path = src/'renderer/sync.rs'
    change('let seat = existing.unwrap_or_default();','''let mut seat = existing.unwrap_or_default();
        if seat.ticket!=0 && !self.session.visible(0,id.0,seat.ticket,seat.serial.unwrap_or_default()).unwrap() {
            assert!(seat.serial.is_none(),"expired seat serial");
        }
        seat.ticket=self.session.take(0,id.0,seat.ticket).unwrap();
        assert_ne!(seat.ticket,0,"expired seat");''')
    change('match crate::rc_native::rc_seat_finish(', 'let action=crate::rc_native::rc_seat_finish(')
    change('!seat.schedule.is_empty(),seat.serial.is_some()).unwrap(){','''!seat.schedule.is_empty(),seat.serial.is_some()).unwrap();
        assert!(self.renderer.session.publish(0,self.id.0,seat.ticket,action,seat.serial.unwrap_or_default(),seat.epoch).unwrap());
        match action {''')
    change('let seat = self.seats.remove(ViewKey(view));','''let seat = self.seats.remove(ViewKey(view));
        if let Some(s)=&seat {
            if s.ticket!=0 { assert!(self.session.forget(0,view.0,s.ticket).unwrap()); }
        }''')

    for name in ('renderer.rs','renderer/world.rs'):
        path=src/name
        text=path.read_text().replace('OrderedSet<(Owner, u64)>','KnownSet').replace('OrderedSet::new()','KnownSet::default()')
        path.write_text(text.replace('KeyMap, KeySet, OrderedSet','KeyMap, KeySet'))
    with (src/'renderer.rs').open('a') as handle:
        handle.write(Path(__file__).with_name('known.rs').read_text())

    path=src/'renderer.rs'
    change('    revision: Revision,','    clock: crate::rc_native::RcSyncClock,')
    change('            revision: Revision(0),','            clock: crate::rc_native::rc_renderer_new().unwrap(),')
    path=src/'renderer/world.rs'
    change('''        let over = !same || looks.starts_over(self.serial);
        if over || sim.tick() != self.tick || self.fault(RenderFault::CountsPresents) {''','''        let counts=self.fault(RenderFault::CountsPresents);
        let phase=crate::rc_native::rc_sync_world(&mut self.clock,same,looks.starts_over(self.serial),sim.tick().0,counts).unwrap();
        let over=phase&2!=0;
        if phase&1!=0 {''')
    change('''        if !same {
            self.lifetime = Some(sim.lifetime().clone());
            self.revision = Revision(0);''','''        if phase&4!=0 {
            self.lifetime = Some(sim.lifetime().clone());''')
    change('self.revision = world.revision();','self.clock.revision=world.revision().0;')
    change('(self.serial, self.tick) = (looks.serial(), sim.tick());','''self.clock=crate::rc_native::rc_sync_commit(&self.clock,looks.serial(),sim.tick().0).unwrap();
        (self.serial,self.tick)=(self.clock.serial,Tick(self.clock.tick));''')
    path.write_text(path.read_text().replace('self.revision','Revision(self.clock.revision)'))
    path=src/'renderer/sync.rs'
    change('''        self.last_sync = self.counters.bytes_uploaded - before.bytes_uploaded;
        // A record removed marks no byte of its own and still changes the picture.
        if world != before || self.counters != views {
            self.epoch += 1;
        }''','''        assert!(crate::rc_native::rc_renderer_sync(&mut self.clock,self.epoch,before.bytes_uploaded,
            self.counters.bytes_uploaded,world!=before,self.counters!=views).unwrap());
        self.last_sync=self.clock.uploaded;
        self.epoch=self.clock.epoch;''')
    skip='sim.tick().0 != last && self.fault(RenderFault::ViewsRunOnce)'
    assert path.read_text().count(skip)==2
    path.write_text(path.read_text().replace(skip,
        '!crate::rc_native::rc_renderer_advance(sim.tick().0,last,self.fault(RenderFault::ViewsRunOnce)).unwrap()'))
