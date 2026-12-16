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
    change('    moved_entities: Vec<u32>,', '    motion: motion_host::host::Session,')
    change('            moved_entities: Vec::new(),','''            motion: {
                let mut motion=motion_host::host::Session::new(1).unwrap();
                motion.create(0).unwrap();
                motion
            },''')
    change('    revision: Revision,','    clock: crate::rc_native::RcSyncClock,')
    change('            revision: Revision(0),','            clock: crate::rc_native::rc_renderer_new().unwrap(),')
    path=src/'renderer/world.rs'
    change('for (owner, look) in given.iter() {','let snapshot=given.snapshot();\n        for (owner, look) in &snapshot {')
    change('for key in self.given.iter() {\n                self.known.insert(key.clone());', 'for key in self.given.snapshot() {\n                self.known.insert(key);')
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
    change('for (owner, look) in seat.known.iter() {','let snapshot=seat.known.snapshot();\n        for (owner, look) in &snapshot {')
    change('let Rows { mut by, mut placed }', 'let Rows { mut by, placed }')
    change('self.moved_entities.clear();','''let probe=self.fault(RenderFault::ProbeEveryMover);
        assert!(self.motion.begin(0,probe).unwrap());''')
    change('''if self.fault(RenderFault::ProbeEveryMover) {
            self.moved_entities.push(slot);
        }''','assert!(self.motion.record_mover(0,slot).unwrap());')
    change('''        #[cfg(debug_assertions)]
        let probe_all = self.fault(RenderFault::ProbeEveryMover);''','')
    change('''if probe_all {
                    for index in &self.moved_entities {''','''{
                    let mut cursor=0;
                    while let Ok(index)=u32::try_from(self.motion.probe(0,cursor).unwrap()) {
                        cursor+=1;''')
    change('index: *index,','index,')
    change('''let equal = self.observed(index) == pose;
            if breaks || !equal {
                self.moved(index, &pose, equal);
            }''','''let old=pose_map::bits(&self.observed(index));
            match self.motion.compare(0,&old,&pose_map::bits(&pose),breaks).unwrap() {
                0=>(), 1=>self.moved(index,&pose,false), 2=>self.moved(index,&pose,true),
                _=>unreachable!(),
            }''')
    change('if self.observed(slot) != now {','''let old=pose_map::bits(&self.observed(slot));
                if self.motion.compare(0,&old,&pose_map::bits(&now),false).unwrap()==1 {''')
    change('''        placed.extend(self.poses.taken().into_iter().map(|(_, owner)| owner));
        exact_game_core::data::shared_sort_by_with(&mut placed, &mut self.sort, Ord::cmp);
        placed.dedup();
        for owner in placed {''','''        let mut pending=KnownSet::default();
        for owner in placed.into_iter().chain(self.poses.taken().into_iter().map(|(_,owner)|owner)) {
            pending.insert((owner,0));
        }
        for (owner,_) in pending.snapshot() {''')
    change('''            match looks.row::<Place>(&owner).filter(|_| !gone) {
                Some((place, _)) => self.write_pose(slot, place.0, breaks),
                None if self.fault(RenderFault::KeepsRemovedPose) => {}
                None => self.write_pose(slot, Pose::IDENTITY, true),
            }''','''            let value=looks.row::<Place>(&owner);
            let keep=self.fault(RenderFault::KeepsRemovedPose);
            match self.motion.place(0,value.is_some(),gone,keep).unwrap() {
                0=>(), 1=>self.write_pose(slot,Pose::IDENTITY,true),
                2=>self.write_pose(slot,value.unwrap().0.0,breaks),
                _=>unreachable!(),
            }''')
    path=src/'renderer/pose_map.rs'
    change('fn bits(pose:', 'pub(super) fn bits(pose:')

    path=src/'renderer/sync.rs'
    change('crate::rc_native::rc_registration_has(slot.registered.header,2).unwrap()',
           'self.state.selector(self.identity,producer as u32,2)')
    path=src/'renderer.rs'
    change('    breaks: Vec<u32>,','    breaks: Vec<u32>,\n    order_keys: order_host::host::Session,')
    change('            breaks: Vec::new(),','''            breaks: Vec::new(),
            order_keys: {
                let mut keys=order_host::host::Session::new(1).unwrap();
                keys.create(0).unwrap();
                keys
            },''')
    path=src/'renderer/world.rs'
    change('''        let mut breaks = std::mem::take(&mut self.breaks);
        breaks.clear();
        breaks.extend(looks.breaks().iter().map(|entity| entity.index));
        exact_game_core::data::shared_sort_by_key_with(&mut breaks, &mut self.sort, |&i| i as u64);
        breaks.dedup();''','''        let keys=&mut self.order_keys;
        assert!(keys.begin(0).unwrap());
        for entity in looks.breaks() {
            assert!(keys.add(0,u64::from(entity.index),false,&[],0,false).unwrap());
        }
        // SortFault::Allocate discards scratch for nontrivial sorts.
        if looks.breaks().len()>1 && self.fault(RenderFault::AllocateSort) {
            self.breaks=Vec::new();
        }
        let mut breaks=std::mem::take(&mut self.breaks);
        breaks.resize(looks.breaks().len(),0);
        let used=self.order_keys.finish(0,true,&mut breaks).unwrap() as usize;
        assert!(used<=breaks.len());
        breaks.truncate(used);''')
    change('''                exact_game_core::data::shared_sort_by_with(rows, &mut self.sort, |a, b| {
                    a.order().cmp(&b.order())
                });
                rows.dedup_by(|a, b| a.key() == b.key());''','''                let keys=&mut self.order_keys;
                assert!(keys.begin(0).unwrap());
                for row in rows.iter() {
                    let (owner,look)=row.key();
                    let (instance,hi,lo,key)=match owner {
                        Owner::Entity(e)=>(false,e.index,e.generation,&[][..]),
                        Owner::Instance{scope:(a,b),key}=>(true,*a,*b,key.as_ref()),
                    };
                    let scope=(u64::from(hi)<<32)|u64::from(lo);
                    assert!(keys.add(0,scope,instance,key,look,matches!(row,LookRow::Known(..))).unwrap());
                }
                if rows.len()>1 && self.fault(RenderFault::AllocateSort) {
                    self.breaks=Vec::new();
                }
                let order=&mut self.breaks;
                order.resize(rows.len(),0);
                let used=self.order_keys.finish(0,false,order).unwrap() as usize;
                *rows=order[..used].iter().map(|&i|rows[i as usize]).collect();''')

    change('''self.state.subscribed()
            || self
                .slots
                .iter()
                .any(|s| crate::rc_native::rc_registration_has(s.registered.header,2).unwrap() || s.registered.pose_order.is_some())''',
           'self.state.subscribed() || self.state.selector(self.identity,0,5)')
