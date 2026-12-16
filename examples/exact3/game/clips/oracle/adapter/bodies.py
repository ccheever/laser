dependents=["exact-game-asset-bake","exact-game-belfry","exact-game-guide"]
replace_body("library","fn hash(","crate::laser_lane::gcx_id(name.as_bytes()).unwrap()")
replace_body("play","pub(crate) fn fraction(","crate::laser_lane::gcx_fraction(phase).unwrap()")
replace_body("play","pub fn done(self,","crate::laser_lane::gcx_done(self.pos,end,mode as u32,ahead,self.crossed).unwrap()")
replace_body("play","pub fn after(self,", """
let r=crate::laser_lane::gcx_after(self.pos,end,mode as u32,ahead,self.back,self.crossed,d as u64,(d>>64) as u64).unwrap();
Run{pos:r.pos,back:r.back,crossed:r.crossed}""")
replace_body("play","pub(crate) fn ahead(","""
let r=self.run(clip);
crate::laser_lane::gcx_frame_at(clip.length(),u32::try_from(r.pos).expect("invalid playback position"),self.mode as u32,r.back,r.crossed,self.rate,phase).unwrap()""")
replace_body("sample","fn at(&self,", """
let d=crate::laser_lane::gcx_distance(self.start.0,tick.0,phase,self.rate).unwrap();
let r=crate::laser_lane::gcx_cursor(clip.length(),self.start.0,tick.0,phase,self.rate,self.mode as u32).unwrap();
((u128::from(d.hi)<<64)|u128::from(d.lo),Run{pos:r.pos,back:r.back,crossed:r.crossed})""")
replace_body("sample","pub fn sample(clip:", """
Sampled::one(clip,crate::laser_lane::gcx_sample(clip.length(),tick,phase).unwrap(),UNSEEDED)""")
replace_body("blend","pub(crate) fn weights_at(", """
let to=crate::laser_lane::gcx_fade_weight(self.elapsed,self.ticks,self.ease as u32,phase).unwrap();
[1.0-to,to]""")
replace_body("blend","pub fn winner(", """
let [a,b,c]=self.weights;
crate::laser_lane::gcx_winner(a,b,c).unwrap() as usize""")
# Preserve the public Data record and its diagnostic fragments, replacing the
# calculation (including the two development faults) with the generated API.
p=src/"motion.rs"
s=p.read_text()
s=s[:s.index("/// The series")]+(here/"oracle/adapter/spring.rs").read_text()
p.write_text(s)
# Both readers below call K. Remove the unused arithmetic macro entirely.
(src/"interpolation.rs").write_text("")
p=src/"curves.rs"
s=p.read_text()
p.write_text((here/"oracle/adapter/curves.rs").read_text()+s[s.index("#[cfg(test)]"):])
replace_body("clip","pub(crate) fn value_at(", "crate::curves::read(c.kind,c.keys.len(),|i|c.keys[i],pos,seeded).unwrap()")
replace_body("clip","pub(crate) fn value_from(", "crate::curves::read(kind,len,key,pos,seeded).unwrap()")
replace_body("clip","pub(crate) fn blend(", "crate::curves::weighted(kind,values,seeded).unwrap()")
replace_body("clip","fn frame(","crate::laser_lane::gcx_frame(f).unwrap()")
replace_body("clip","fn check_cubic(","""
let mut lanes=[0.;16];
for (i,v) in [a.value,b.value,tangents.0,tangents.1].iter().enumerate(){
    lanes[4*i..4*i+4].copy_from_slice(v);
}
let r=crate::laser_lane::gcx_cubic_bound(kind as u32,b.tick-a.tick,&lanes).unwrap();
match r.status {
    0=>Ok(()),
    812=>Err(no::cubic_bound(no::Scientific(r.value))),
    813=>Err(no::cubic_rotation(no::Fixed3(r.value),no::Fixed3(r.mid),SHORTEST)),
    _=>unreachable!()
}""")
p=src/"clip.rs"
s=p.read_text()
a=s.index("            if key.tick >")
b=s.index("            // A next key",a)
p.write_text(s[:a]+"""
            let mut lanes=[0.;12];
            lanes[..4].copy_from_slice(&key.value);
            let tag=match key.interp {
                Interp::Step=>0, Interp::Linear=>1,
                Interp::Cubic{out,into}=>{
                    lanes[4..8].copy_from_slice(&out);
                    lanes[8..].copy_from_slice(&into);
                    2
                }
            };
            let prev=if k==0 {0}else{c.keys[k-1].tick};
            match crate::laser_lane::gcx_check_key(c.kind as u32,key.tick,p.length,prev,k==0,tag,&lanes).unwrap(){
                0=>{},
                806=>return refuse(no::key_tick(key.tick)),
                807=>return refuse(no::finite(c.kind.name())),
                808=>return refuse(no::rotation()),
                809=>return refuse(no::frame()),
                _=>unreachable!()
            }
"""+s[b:])
replace_body("library","pub(crate) fn weights(","""
let mut local=[0.;64];
let mut spill;
let n=self.points.len().checked_mul(2).and_then(|n|u32::try_from(n).ok()).expect("too many point coordinates") as usize;
let points=if n<=local.len(){&mut local[..n]}else{
    spill=vec![0.;n];
    &mut spill[..]
};
for (pair,p) in points.chunks_exact_mut(2).zip(&self.points){pair.copy_from_slice(&p.at);}
let w=crate::laser_lane::gcx_weights(points,self.triangles.as_flattened(),param[0],param[1],seeded!(seeded,Extrapolates)).unwrap();
if w.status==824 {return Err(no::parameter(self.name.clone(),param[0],param[1]).into());}
assert_eq!(w.status,0);
Ok(Weights{clips:[w.i,w.j,w.k].map(|i|self.points[i as usize].clip),weights:[w.a,w.b,w.c]})""")
replace_body("blend","fn place(", "crate::laser_lane::gcx_place(s as u64,(s>>64) as u64,end,self.den).unwrap()")
p=src/"blend.rs"
s=p.read_text()
a=s.index("        // A weight of at most")
b=s.index("\n    }",a)
s=s[:a]+"""
        let [a,b,c]=weights.weights;
        let r=crate::laser_lane::gcx_mix(a,b,c,clips[0].length(),clips[1].length(),clips[2].length()).unwrap();
        Ok(Mix{weights,clips,sum:r.sum,den:r.den})"""+s[b:]
a=s.index("    /// Where it is through its cycle")
b=s.index("    /// The clock's travel over",a)
s=s[:a]+"""    fn clock(&self,mix:&Mix,part:u64,seeded:Seeded)->crate::laser_lane::GcxSpan {
        let sum=if seeded!(seeded,Unsummed){CYCLE}else{mix.sum};
        let r=crate::laser_lane::gcx_span(self.fraction,self.rest,self.over,mix.den,sum,part,self.rate,
            self.mode as u32,self.back,self.crossed,seeded!(seeded,DropsRest)).unwrap();
        if r.status==383 {crate::refusal::blend_fraction(self.fraction,CYCLE);}
        r
    }
"""+s[b:]
a=s.index("        let end = mix.cycle();")
b=s.index("        Some((moved, rooted))",a)
s=s[:a]+"""        let r=self.clock(mix,1<<16,seeded);
        (self.fraction,self.rest,self.over)=(r.fraction,r.rest,r.over);
        (self.back,self.crossed)=(r.back,r.crossed);
"""+s[b:]
p.write_text(s)
replace_body("blend","pub(crate) fn span(","""
let r=self.clock(mix,part,seeded);
((u128::from(r.start_hi)<<64)|u128::from(r.start_lo),(u128::from(r.end_hi)<<64)|u128::from(r.end_lo))""")
p=src/"frame.rs"
s=p.read_text()
a=s.index("            let end = u64::from(e.length)")
b=s.index("            if let Some(f) = self.fade",a)
p.write_text(s[:a]+"""
            let (start,step,den)=self.blend.unwrap_or_default();
            e.position=crate::laser_lane::gcx_snapshot(e.length,u32::try_from(c.run.pos).expect("invalid frame clock"),c.mode as u32,c.run.back,
                c.run.crossed,c.rate,phase,start as u64,(start>>64) as u64,step as u64,(step>>64) as u64,den).unwrap();
"""+s[b:])


# Replace both id vectors, sort closures, distinct and all five searches.
p=src/"library.rs"
s=p.read_text().replace("self, shared_sort_by, DecodeError","self, DecodeError")
s=s.replace("ids: Rc<(Vec<ClipId>, Vec<SpaceId>)>","ids: Rc<(Directory, Directory)>")
a=s.index("/// Names refused:")
b=s.index("impl Library {",a)
s=s[:a]+(here/"oracle/adapter/directory.rs").read_text()+"\n"+s[b:]
a=s.index("        shared_sort_by(&mut contents.clips")
b=s.index("        let mut hash",a)
s=s[:a]+"""        let clips=directory("clips","ClipId",&mut contents.clips,|c|c.name())?;
        let spaces=directory("blend spaces","SpaceId",&mut contents.spaces,|s|&s.name)?;
        for space in &contents.spaces {
            space.check(|id| (k::gcx_search(&clips.rows,id.0).unwrap() as usize)<clips.rows.len())?;
        }
"""+s[b:]
p.write_text(s)
for i,method,ty in [(0,"clip","ClipId"),(1,"space","SpaceId")]:
    lookup="id" if i==0 else "space_id"
    replace_body("library",f"pub fn {lookup}(&self,",f"""
let d=&self.ids.{i};
let id={ty}::of(name);
k::gcx_named(&d.rows,&d.pool,id.0,name.as_bytes(),seeded!(self.seed(),IdAlone)).unwrap().then_some(id)""")
    replace_body("library",f"pub fn {method}(&self,",f"""
let d=&self.ids.{i};
let i=k::gcx_search(&d.rows,id.0).unwrap() as usize;
self.contents.{method}s.get(i).unwrap_or_else(||crate::refusal::no_{method}(id.0,d.rows.len()))""")
