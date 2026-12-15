# Host services for K's body and motion requests.
path=target/'src/character.rs'
c=path.read_text()
c=c.replace('fn kv(v:Vec3)', '''fn kp(p:Pose)->k::GMPose {
    let q=p.rotation;
    k::GMPose{t:kv(p.translation),s:kv(p.scale),q:k::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w}}
}
fn kv(v:Vec3)''')
c=c.replace('if end != start || has(seeds, Seed::NeverRests) {','if k::kin_moved(kv(start),kv(end),has(seeds,Seed::NeverRests)).unwrap() {')
c=c.replace('match since.filter(|_| !gone) {','match k::kin_body_query(since.is_some(),gone,has(seeds,Seed::VolumeGoneUnseen),has(seeds,Seed::VolumesUnread)).unwrap() {')
c=c.replace('Some(since) => {\n                read.extend','1 => {\n                let since=since.unwrap();\n                read.extend').replace('None if has(seeds, Seed::VolumesUnread) => w','2 => w').replace('None => w.query::<&Body>()','_ => w.query::<&Body>()')
a=c.index('            let half = Vec3::new(c.radius')
b=c.index('        let now = engine::marks',a)
c=c[:a]+'''            let half=rv(k::kin_extent(c.radius,c.height).unwrap());
            let op=k::kin_body_write(w.has::<Collider>(e),w.get::<Extent>(e).is_some_and(|x|x.half==half),
                w.get::<Layers>(e).is_some_and(|x|*x==Layers(0)),has(seeds,Seed::LayersWithBox)).unwrap();
            if op&1!=0 {w.insert(e,Extent{half});}
            if op&2!=0 {w.insert(e,Layers(0));}
        }
'''+c[b:]
a=c.index('    let by = match has(m.seeds(), Seed::CarryOffPlane)')
b=c.index('\n}',a)
c=c[:a]+'''    let op=k::kin_ride_motion(&kp(at),kv(local),kv(start),m.plane_k(),
        has(m.seeds(),Seed::CarryOffPlane),has(m.seeds(),Seed::CarriedTwice)).unwrap();
    let mut p=start;
    for _ in 0..op.action {p=m.carry(p,rv(op.direction),r.ground);}
    (p,p==rv(op.origin))'''+c[b:]
c=replace(c,'fn kept(','''    let was=w.get::<Riding>(e).map(|r|*r);
    let on=walked.ground.and_then(|g|Some((g,w.admit_world_pose(g.index,&*w.get::<WorldPose>(g)?))));
    let seeds=w.capability::<Kinematic>().seeds();
    let at=on.map_or(Pose::IDENTITY,|(_,p)|p);
    let same=was.zip(on).is_some_and(|(r,(g,_))|r.ground==g);
    let r=k::kin_keep(&kp(at),kv(points[0]),kv(points[1]),kv(points[2]),
        kv(was.map_or(Vec3::ZERO,|x|x.local)),on.is_some(),was.is_some(),same,whole,
        has(seeds,Seed::BlockedCarryKept),has(seeds,Seed::ScaleProduct),has(seeds,Seed::AnchorRewritten)).unwrap();
    walked.moved=rv(r.moved);
    match r.action {
        0=>{},
        1=>w.insert(e,Riding{ground:on.unwrap().0,local:rv(r.local)}),
        2=>drop(w.remove::<Riding>(e)),
        _=>unreachable!()
    }''')
a=c.index('    let grow=k::kin_grow')
b=c.index('    near.clear();',a)
c=c[:a]+'''    let bounds=k::kin_bounds(reach,m.c.height,m.c.skin,kv(p),kv(motion)).unwrap();
    let (lo,hi)=(rv(bounds.lo),rv(bounds.hi));
'''+c[b:]
c=c.replace('any || b.on & m.c.touches != 0','k::kin_blocks(b.on,m.c.touches,any).unwrap()')
c=c.replace('half_height: c.height * 0.5 - c.radius,','half_height:k::kin_mover(&c.value(),true).unwrap().half,')
a=c.index('        let half_height = c.height')
b=c.index('        Mover {',a)
c=c[:a]+'''        let spec=k::kin_mover(&c.value(),has(seeds,Seed::FixedReach)).unwrap();
        let body=Shape::Capsule{radius:c.radius,half_height:spec.half};
        let shape=Shape::Capsule{radius:spec.radius,half_height:spec.half};
'''+c[b:]
c=c.replace('math::cos(c.slope)','spec.cosine').replace('c.skin * 0.125','spec.least').replace('c.plane.map(Vec3::normalize_or_zero)','c.plane.map(|_|rv(spec.plane))')
c=replace(c,'fn supports(','''        let loose=has(self.seeds(),Seed::SlopeLoose);
        let probe=k::kin_support(kv(h.point),kv(h.normal),self.cos,self.c.skin,loose,self.sourced).unwrap();
        let ray=Ray{origin:rv(probe.origin),direction:rv(probe.direction),max:probe.distance,filter:self.filter};
        let top=match probe.action {
            0=>return false,
            1=>return true,
            2=>self.view.raycast(&ray),
            3=>{
                self.sweep_all(ray.origin,ray.direction*ray.max,Shape::Box{half:Vec3::ZERO});
                self.hits.borrow().0.first().copied()
            },
            _=>unreachable!()
        };
        top.is_some_and(|h|k::kin_top(h.distance,h.normal.y,self.cos,loose).unwrap())''')
c=c.replace('Vec3::new(0.0, -8.0 * skin, 0.0)','rv(k::kin_probe_down(skin).unwrap())')
c=replace(c,'fn commit(','''        if k::kin_commit_direct(kv(from),kv(to),room,has(self.seeds(),Seed::Unrounded)).unwrap() {return to;}
        let mut q=to;
        for i in 0.. {
            let r=k::kin_reverse(kv(q),kv(from),i,self.clear(q)).unwrap();
            q=rv(r.origin);
            if r.action==0 {return q;}
        }
        unreachable!()''')
c=replace(c,'fn out(&self,', '''        let skin=self.c.skin;
        let mut r=k::kin_leave_new(kv(start),has(self.seeds(),Seed::DeepestAndSkin)).unwrap();
        loop {
            let p=rv(r.position);
            let (answer,hit)=match r.action {
                0=>return Ok(p),
                1|2=>{
                    let h=self.within(p,if r.action==1 {self.shape} else {self.body});
                    (h.map_or(Vec3::ZERO,|h|h.normal),h)
                },
                3=>(self.push(p,skin),None),
                4=>return Ok(self.ease(p)),
                5=>return Err(Entity{index:(r.first>>32) as u32,generation:r.first as u32}),
                _=>unreachable!()
            };
            let entity=hit.map_or(0,|h|((h.entity.index as u64)<<32)|h.entity.generation as u64);
            r=k::kin_leave(&r,skin,hit.map_or(0.0,|h|h.depth),kv(answer),hit.is_some(),entity).unwrap();
        }''')
c=replace(c,'fn ease(&self,','''        let push=self.push(p,0.0);
        if push==Vec3::ZERO {return p;}
        let (found,room)=self.first(p,push);
        let to=rv(k::kin_eased(kv(p),kv(push),found.map_or(0.0,|h|h.distance),found.is_some()).unwrap());
        if p==to {p} else {self.commit(p,to,room)}''')
path.write_text(c)
c=c.replace('fn kp(p:Pose)','fn entity_key(e:Entity)->u64{((e.index as u64)<<32)|e.generation as u64}\nfn kp(p:Pose)')
a=c.index('        let length = motion.length();',c.index('fn blocking('))
b=c.index('        let mut room',a)
c=c[:a]+'''        let probe=k::kin_direction(kv(motion)).unwrap();
        let (dir,length)=(rv(probe.direction),probe.distance);
'''+c[b:]
a=c.index('        let past = match has(')
b=c.index('        let (hit, room)',a)
c=c[:a]+'''        let met=has(self.seeds(),Seed::GroundBodyMet);
        self.hits.borrow_mut().0.retain(|h|k::kin_past(entity_key(me),entity_key(ground),entity_key(h.entity),met).unwrap());
'''+c[b:]
c=c.replace('dir*(s.length+16.0*skin)','rv(k::kin_extended(kv(dir),s.length,skin).unwrap())')
a=c.index('                            let cos= -dir.dot')
b=c.index('                            h\n',a)
c=c[:a]+'''                            h.distance=k::kin_retract(kv(dir),kv(h.normal),h.distance,s.length,skin).unwrap();
'''+c[b:]
c=c.replace('s.stage!=1 || !has(self.seeds(),Seed::CeilingIgnored)','k::kin_stage_cast(s.stage,has(self.seeds(),Seed::CeilingIgnored)).unwrap()')
c=c.replace('use exact_game_core::data::{shared_sort_by_with, SortScratch};','')
c=c.replace('type Lists = (Vec<Hit>, SortScratch, Vec<Entity>);',
            'type Lists = (Vec<Hit>, HitScratch, Vec<Entity>);\n'+Path('oracle/adapter/hits.rs').read_text())
c=c.replace('shared_sort_by_with(hits, sort, Hit::order);','sort.arrange(hits,false);')
a=c.index('        let order: fn(&Hit, &Hit)')
b=c.index('        hits.first().copied()',a)
c=c[:a]+'        sort.arrange(hits,true);\n'+c[b:]
assert c.count('sort.arrange(')==2 and 'shared_sort_by_with' not in c
c=c.replace('h.depth > 0.0','k::kin_penetrates(h.depth).unwrap()').replace('h.depth <= 0.0','k::kin_clear(h.depth).unwrap()')
c=c.replace('since != Some(marks.revision())','k::kin_body_refresh(since.is_some(),since.map_or(0,|r|r.0),marks.revision().0).unwrap()')
c=c.replace('bodies.get(i).is_some() && colliders.get(i).is_none()','k::kin_body_gone(bodies.get(i).is_some(),colliders.get(i).is_some()).unwrap()')
path.write_text(c)
