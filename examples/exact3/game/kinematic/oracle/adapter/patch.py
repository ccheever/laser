patch('touching.rs',{'fn of(a: Entity':'''        let pack = |e: Entity| ((e.index as u64) << 32) | e.generation as u64;
        if laser_k::kin_pair_of(pack(a),pack(b)).unwrap()==pack(a) {
            Pair {low:a,high:b}
        } else {
            Pair {low:b,high:a}
        }'''})
lib=(base/'src/lib.rs').read_text()
lib=lib.replace('_seeds & (1 << _seed as u64) != 0','laser_k::kin_has(_seeds,_seed as u32).unwrap()')
lib=lib.replace('w.capability_mut::<Kinematic>().seeds |= 1 << seed as u64;', 'let me=w.capability_mut::<Kinematic>(); me.seeds=laser_k::kin_inject(me.seeds,seed as u32).unwrap();')
lib=lib[:lib.index('        if has(self.seeds(), Seed::TouchingOutsideSaved)')]+'''        let flags=laser_k::kin_restore(self.since.is_some(), self.bodies.is_some(),
            has(self.seeds(),Seed::TouchingOutsideSaved),has(self.seeds(),Seed::RestoreKeepsBodies),
            has(self.seeds(),Seed::ForkKeepsRevision),has(self.seeds(),Seed::RestoreRebuilds),
            has(self.seeds(),Seed::ObservationKept)).unwrap();
        if flags&1!=0 {(self.since,self.bodies)=(mark.since,mark.bodies);}
        if flags&2!=0 {self.derived.by_high=if flags&4!=0{mark.by_high.clone()}else{None};}
        if flags&8!=0 {self.derived.seen.clone_from(&mark.seen);}
    }

'''+lib[lib.index('    fn save(&self, _: &mut Writer)'):]
(target/'src/lib.rs').write_text(lib)
p=target/'src/touching.rs'
t=p.read_text()
t=t[:t.index('    if has(seeds, Seed::SensorPairsIgnored)')]+'''    laser_k::kin_pairing(ca.sensor,cb.sensor,ca.on,cb.on,ca.touches,cb.touches,has(seeds,Seed::SensorPairsIgnored)).unwrap()
}
'''+t[t.index('fn sensing('):]
t=replace(t,'fn sensing(','''    r.get::<Collider>(e).is_some_and(|c|laser_k::kin_sensing(e==s.owner(),c.sensor,c.touches,s.on()).unwrap())''')
t=t.replace('since.is_none() || fresh || has(seeds, Seed::LooksAtAll)','laser_k::kin_refresh(since.is_some(),fresh,has(seeds,Seed::LooksAtAll)).unwrap()')
t=t.replace('if now != was {','let delta=laser_k::kin_phase(was,now).unwrap(); if delta!=0 {').replace('grows += if now { 1 } else { -1 };','grows+=i64::from(delta);')
t=t.replace('let total = pairs.len() as i64 + grows;', '').replace('if total > most as i64 && !early {','let total=laser_k::kin_limit(pairs.len() as u64,grows,most as u64,early).unwrap(); if total!=0 {')
p.write_text(t)
c=(base/'src/character.rs').read_text()
c=c[:c.index('impl Character {')]+'''
use laser_k as k;
fn kv(v:Vec3)->k::GMV3 {k::GMV3{x:v.x,y:v.y,z:v.z}}
fn rv(v:k::GMV3)->Vec3 {Vec3::new(v.x,v.y,v.z)}
impl From<k::KinCharacter> for Character {
    fn from(c:k::KinCharacter)->Self{
        Self{radius:c.radius,height:c.height,slope:c.slope,step:c.step,snap:c.snap,skin:c.skin,
            touches:c.touches,plane:(c.planar!=0).then(||rv(c.plane))}
    }
}
impl Character {
    fn value(&self)->k::KinCharacter{
        k::KinCharacter{radius:self.radius,height:self.height,slope:self.slope,step:self.step,
            snap:self.snap,skin:self.skin,touches:self.touches,plane:kv(self.plane.unwrap_or_default()),planar:self.plane.is_some().into()}
    }
    pub fn new(radius:f32,height:f32)->Self{k::kin_character_new(radius,height).unwrap().into()}
    pub fn in_plane(self,normal:Vec3)->Self{k::kin_character_in_plane(&self.value(),kv(normal)).unwrap().into()}
    fn check(&self,e:Entity){
        if k::kin_refusal(&self.value(),kv(Vec3::ZERO),true,false,true).unwrap()==320 {crate::refusal::character_invalid(e,*self);}
    }
}
'''+c[c.index('#[derive(Clone, Copy, Debug, PartialEq)]\n#[non_exhaustive]'):]
c=c.replace('if !(motion.x.is_finite() && motion.y.is_finite() && motion.z.is_finite()) {','if k::kin_refusal(&c.value(),kv(motion),true,false,true).unwrap()==322 {')
c=c[:c.index('fn level(v:')]+'''fn level(v:Vec3)->Vec3{rv(k::kin_level(kv(v)).unwrap())}
fn far(v:Vec3)->f32{k::kin_far(kv(v)).unwrap()}
fn toward(x:f32,to:f32)->f32{k::kin_toward(x,to).unwrap()}
'''+c[c.index("impl<'a> Mover<'a>"):]
c=replace(c,'fn flat(','''        rv(k::kin_flat(kv(v),self.plane_k()).unwrap())
    }
    fn plane_k(&self)->k::GMV3{
        kv(self.plane.filter(|_|!has(self.seeds(),Seed::PlaneIgnored)).unwrap_or_default())''')
c=replace(c,'fn turned(', '        rv(k::kin_turned(kv(v),kv(n),self.plane_k()).unwrap())')
c=replace(c,'fn walkable(', '        k::kin_walkable(n.y,self.cos,has(self.seeds(),Seed::SlopeLoose)).unwrap()')
c=replace(c,'fn makes(', '        k::kin_makes(d,self.least,has(self.seeds(),Seed::NeverRests)).unwrap()')
c=replace(c,'fn slide(',Path('oracle/adapter/slide.rs').read_text())
c=replace(c,'fn push(','''        let mut push=kv(Vec3::ZERO);
        for h in &self.hits.borrow().0 {
            push=k::kin_push(push,kv(h.normal),self.plane_k(),h.depth,off).unwrap();
        }
        rv(k::kin_round_push(kv(p),push).unwrap())''')
c=c[:c.index('        let rounding =')]+'''        if k::kin_commit_direct(kv(from),kv(to),room,has(self.seeds(),Seed::Unrounded)).unwrap(){
'''+c[c.index('            return to;',c.index('        let rounding =')):]
c=c[:c.index('            let closing =')]+'''            let block=k::kin_blocking(kv(dir),kv(h.normal),length,h.distance,self.c.skin,h.depth,room).unwrap();
            if block.stop!=0 {return (Some(*h),block.room);}
            room=block.room;
'''+c[c.index('        }\n        (None, room)'):]
(target/'src/character.rs').write_text(c)
c=replace(c,'fn walk(&self,',Path('oracle/adapter/walk.rs').read_text())
c=replace(c,'fn step(&self,',Path('oracle/adapter/step.rs').read_text())
c=c.replace('hit.distance * hit.normal.y <= skin','k::kin_ground(hit.distance,hit.normal.y,skin).unwrap()')
c=c.replace('if deep >= least || i == OUT {','if k::kin_out(deepest.depth,skin,least,i as u32).unwrap()==2 {')
c=c.replace('match first.is_some() || within > ease {','match k::kin_ease(kv(p),skin,within,first.is_some()).unwrap() {')
(target/'src/character.rs').write_text(c)
t=t.replace('tested: Vec<Pair>', 'tested: Vec<[u64;2]>,\n    owners: Vec<u64>').replace('d.tested.push(*p)', 'd.tested.push(words(*p))').replace('d.tested.push(p)', 'd.tested.push(words(p))').replace('d.tested.push(p.swapped())','d.tested.push(words(p.swapped()))')
t=t.replace('d.tested.push(Pair::of(e, o.entity))','d.tested.push(words(Pair::of(e, o.entity)))').replace('d.tested.push(Pair::of(e, s.owner()))','d.tested.push(words(Pair::of(e, s.owner())))')
t=t.replace('shared_sort_by_with(&mut d.tested, &mut d.sort, Ord::cmp);\n    d.tested.dedup();','let used=laser_k::kin_tested(d.tested.as_flattened_mut()).unwrap(); d.tested.truncate(used as usize);')
t=t.replace('for &pair in &d.tested {','for &[lo,hi] in &d.tested {let pair=Pair{low:entity(lo),high:entity(hi)};')
t+='''
fn word(e:Entity)->u64{(e.index as u64)<<32|e.generation as u64}
fn words(p:Pair)->[u64;2]{[word(p.low),word(p.high)]}
fn entity(v:u64)->Entity{Entity{index:(v>>32) as u32,generation:v as u32}}
'''
t=t[:t.index('    let of = |owner:')]+'''    d.owners.clear();
    d.owners.extend(sources.iter().map(|s|word(s.owner())));
    let of=|owner:Entity,shown:&[&dyn Changes]|laser_k::kin_rank(&d.owners[..shown.len()],word(owner),by_owner).unwrap() as usize;
'''+t[t.index('    let gone = |s: &Seen|'):]
t=t.replace('let keep = kept || was.is_some_and(same);','let keep=laser_k::kin_seen(kept,was.is_some_and(|x|x.on==on),was.is_some_and(same)).unwrap();')
p.write_text(t)
c=c.replace('reach.max(c.radius).max(c.height * 0.5)','k::kin_reach(reach,c.radius,c.height).unwrap()')
c=c[:c.index('    let grow = reach')]+'''    let grow=k::kin_grow(reach,m.c.height,m.c.skin,kv(p),kv(motion)).unwrap();
'''+c[c.index('    let q = p + motion;'):]
c=c[:c.index('        let pose = Pose {',c.index('fn body_hits_placing'))]+'''        let admitted=reader.admit_world_pose(o,&at);
        let placed_pose=k::kin_body_placement(kv(admitted.translation)).unwrap();
        let pose=Pose{translation:rv(placed_pose.t),scale:rv(placed_pose.s),
            rotation:math::Quat{x:placed_pose.q.x,y:placed_pose.q.y,z:placed_pose.q.z,w:placed_pose.q.w}};
'''+c[c.index('        let placed = place('):]
c=c[:c.index('            let v = at.rotation.inverse()')]+'''            let q=at.rotation;
            let local=rv(k::kin_anchor(kv(end),kv(at.translation),kv(at.scale),k::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w}).unwrap());
'''+c[c.index('            let finite = local.x'):]
c=c[:c.index('        let length = by.length();')]+'''        let to=rv(k::kin_carry(kv(p),kv(by),hit.map_or(0.0,|h|h.distance),self.least,hit.is_some(),has(self.seeds(),Seed::NeverRests)).unwrap());
        if to==p {p} else {self.commit(p,to,room)}
    }
'''+c[c.index('    fn commit(&self,'):]
(target/'src/character.rs').write_text(c)
lib=lib.replace('match L::BODIES','match flags&1!=0').replace('match L::RIDING','match flags&2!=0')
flags='    let flags=laser_k::kin_register(L::PAIRS as u64,L::BODIES,L::RIDING).unwrap();\n'
lib=lib.replace('    let registration = match flags&1',flags+'    let registration = match flags&1').replace('    Box::new(Kinematic {',flags+'    Box::new(Kinematic {')
lib=lib.replace('if !has(self.seeds(), Seed::TouchingOutsideSaved) {','if laser_k::kin_load(has(self.seeds(),Seed::TouchingOutsideSaved)).unwrap() {')
lib=lib[:lib.index('            self.0.set(Work {')]+'''            self.0.set(laser_k::kin_work(&a.into(),&b.into()).unwrap().into());
        }
    }
}

impl From<Work> for laser_k::KinWork {
    fn from(w:Work)->Self {
        Self{looked:w.looked,visited:w.visited,pairs:w.pairs,written:w.written,published:w.published}
    }
}
impl From<laser_k::KinWork> for Work {
    fn from(w:laser_k::KinWork)->Self {
        Self{looked:w.looked,visited:w.visited,pairs:w.pairs,written:w.written,published:w.published}
    }
}
'''+lib[lib.index('components! {'):]
lib=lib.replace('work.0.set(Work::default());','work.0.set(laser_k::kin_reset_work().unwrap().into());')
(target/'src/lib.rs').write_text(lib)
t=t.replace('let whole = has(seeds, Seed::PublishesWhole);','''let whole = has(seeds, Seed::PublishesWhole);
    let published=|total|laser_k::kin_publish(has(seeds,Seed::TouchingOutsideSaved),
        whole,has(seeds,Seed::BoundPerChange),d.changes.len() as u64,total).unwrap();''')
t=t.replace('c.published += all.len() as u64','c.published += published(all.len() as u64)').replace('c.published += d.changes.len() as u64','c.published += published(0)')
p.write_text(t)
c=c[:c.index('    let c = *w',c.index('fn walk_with<'))]+'''    let saved=w.get::<Character>(e).map(|v|*v);
    let value=saved.map(|v|v.value()).unwrap_or_default();
    let transform=w.get::<Transform>(e).map(|v|v.0.translation);
    match k::kin_refusal(&value,kv(motion),saved.is_some(),w.parent(e).is_some(),transform.is_some()).unwrap(){
        0=>{},
        320=>crate::refusal::character_invalid(e,saved.unwrap()),
        321=>crate::refusal::missing_character(e.index,e.generation),
        322=>crate::refusal::non_finite_motion(e.index,e.generation,motion.x,motion.y,motion.z),
        323=>crate::refusal::character_has_parent(e.index,e.generation),
        324=>crate::refusal::missing_transform(e.index,e.generation),
        _=>unreachable!()
    }
    let c=saved.unwrap();
    let start=transform.unwrap();
'''+c[c.index('    w.propagate();',c.index('fn walk_with<')):]
(target/'src/character.rs').write_text(c)
lib=lib.replace('        sort: SortScratch::new(),','''        sort: SortScratch::new(),
        move_keys:Vec::new(), move_order:Vec::new(), moves:Vec::new(),''')
lib=lib.replace('    sort: SortScratch,','''    sort: SortScratch,
    move_keys:Vec<u64>,
    move_order:Vec<u32>,
    moves:Vec<(exact_game_core::Entity,exact_game_core::math::Vec3)>,''')
(target/'src/lib.rs').write_text(lib)
c=c[:c.index('    if !has(me.seeds(), Seed::EachAsGiven)')]+'''    let given=has(me.seeds(),Seed::EachAsGiven);
    me.move_keys.clear();
    me.move_keys.extend(moves.iter().map(|(e,_)|(u64::from(e.index)<<32)|u64::from(e.generation)));
    me.move_order.resize(moves.len(),0);
    assert!(k::kin_walk_each(&me.move_keys,&mut me.move_order,given).unwrap());
    me.moves.clear();
    me.moves.extend_from_slice(moves);
    for (dst,&i) in moves.iter_mut().zip(&me.move_order){*dst=me.moves[i as usize];}
'''+c[c.index('    walked.clear();'):]
(target/'src/character.rs').write_text(c)
digest=Path('oracle/adapter/digest.rs').read_text()
(target/'examples/kinematic_digest.rs').write_text(digest+Path('oracle/adapter/print.rs').read_text())
(target/'examples/kinematic_digest_wasm.rs').write_text(digest+'''
#[no_mangle]
pub extern "C" fn kinematic_digest()->u64 {
    let (script,world)=observe();
    k::kinematic_digest(script,world).unwrap()
}
''')
bench=(base/'examples/kinematic_bench.rs').read_text().split('        let (n, side)')[0]
(target/'examples/kinematic_bench.rs').write_text(bench+Path('oracle/adapter/bench.rs').read_text())
path=target/'src/character.rs'
path.write_text(path.read_text().replace('    fn value(&self)->k::KinCharacter','    pub(crate) fn value(&self)->k::KinCharacter'))
(target/'src/refusal.rs').write_text(Path('oracle/adapter/refusal.rs').read_text())
lib=lib.replace('    let flags=laser_k::kin_register(L::PAIRS as u64,L::BODIES,L::RIDING).unwrap();',
'''    let cfg=laser_k::kin_create(L::PAIRS as u64,L::BODIES,L::RIDING).unwrap();
    let flags=cfg.hooks;''').replace('most: L::PAIRS,','most: cfg.most as usize,').replace('reach: 0.0,','reach: cfg.reach,')
lib=replace(lib,'fn name(&self)', '''        static NAME:std::sync::OnceLock<String>=std::sync::OnceLock::new();
        NAME.get_or_init(||{
            let mut text=[0;32];
            let n=laser_k::kin_name(&mut text).unwrap();
            std::str::from_utf8(&text[..n as usize]).unwrap().into()
        })''')
lib=replace(lib,'fn checkpoint(&self)', '''        let m=self.snapshot();
        Box::new(Mark {
            since:(m.valid&1!=0).then_some(Revision(m.since)),
            bodies:(m.valid&2!=0).then_some(Revision(m.bodies)),
            by_high:match m.pairs {1=>self.derived.by_high.clone(),_=>None},
            seen:match m.seen {2=>self.derived.seen.clone(),_=>None},
            #[cfg(debug_assertions)]
            seeds:m.seeds,
        })''')
lib=lib.replace('impl Kinematic {','''impl Kinematic {
    fn snapshot(&self)->laser_k::KinMark {
        laser_k::kin_checkpoint(self.since.map_or(0,|r|r.0),self.bodies.map_or(0,|r|r.0),self.seeds(),
            self.since.is_some(),self.bodies.is_some(),self.derived.by_high.is_some(),self.derived.seen.is_some()).unwrap()
    }''')
lib=replace(lib,'fn restore(&mut self, checkpoint:', '''        let Some(mark)=checkpoint.downcast_ref::<Mark>() else{return};
        #[cfg(debug_assertions)]
        let seeds=mark.seeds;
        #[cfg(not(debug_assertions))]
        let seeds=0;
        let saved=laser_k::kin_checkpoint(mark.since.map_or(0,|r|r.0),mark.bodies.map_or(0,|r|r.0),seeds,
            mark.since.is_some(),mark.bodies.is_some(),mark.by_high.is_some(),mark.seen.is_some()).unwrap();
        let r=laser_k::kin_rewind(&self.snapshot(),&saved).unwrap();
        #[cfg(debug_assertions)]
        {self.seeds=r.seeds;}
        self.since=(r.valid&1!=0).then_some(Revision(r.since));
        self.bodies=(r.valid&2!=0).then_some(Revision(r.bodies));
        match r.pairs {0=>self.derived.by_high=None,1=>self.derived.by_high.clone_from(&mark.by_high),_=>{}}
        match r.seen {0=>self.derived.seen=None,2=>self.derived.seen.clone_from(&mark.seen),_=>{}}''')
lib=lib.replace('Cost::Bytes(std::mem::size_of::<Mark>() as u64)','Cost::Bytes(laser_k::kin_checkpoint_cost(std::mem::size_of::<Mark>() as u64).unwrap())')
lib=lib[:lib.index('    pub(crate) fn bump(')]+'''    pub(crate) fn bump(&self,_index:u32,_n:u64) {
        #[cfg(debug_assertions)]
        self.0.set(laser_k::kin_bump(&self.0.get().into(),_index,_n).unwrap().into());
    }
    #[inline]
'''+lib[lib.index('    pub(crate) fn add('):]
(target/'src/lib.rs').write_text(lib)
p=target/'src/touching.rs'
t=p.read_text()
for tag,field in enumerate(['looked','visited','pairs','written','published']):
    t=t.replace('work.bump(|c| c.'+field+' += ',f'work.bump({tag},')
p.write_text(t)
for name in ['body','riding']:
    lib=lib.replace(', Data)]\n    #[data(name = "exact.kinematic.'+name+'")]',')]')
lib+='\n'+Path('oracle/adapter/components.rs').read_text()
(target/'src/lib.rs').write_text(lib)
exec(Path('oracle/adapter/mover.py').read_text())
exec(Path('oracle/adapter/contact.py').read_text())
