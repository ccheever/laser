# SIZES is the only constant. Ask the built K library for its two values.
rustc("adapter/sizes.rs","sizes","-C","link-arg="+str(out/"native.o"))
sizes=run(out/"sizes").stdout.strip()
lib=src/"lib.rs"
s=lib.read_text()
a=s.index(" = ",s.index("pub const SIZES:"))+3
b=s.index(";",a)
lib.write_text(s[:a]+sizes+s[b:])
dependents=[]  # No Cargo member depends on the measurement crate.
replace_body("lib","pub fn scramble(","crate::laser_lane::gb_scramble(i).unwrap()")
replace_body("lib","pub fn least(", """
let mut timer=crate::laser_lane::gb_time(runs).unwrap();
while timer.remaining>0 {
    let start=std::time::Instant::now();
    run();
    timer=crate::laser_lane::gb_elapsed(timer,start.elapsed().as_nanos() as f64).unwrap();
}
timer.best""")
replace_body("joins","pub fn matches(","crate::laser_lane::gb_matches(i,self.one_in).unwrap()")
replace_body("joins","pub fn law(", """
let l=crate::laser_lane::gb_join_law(self.entities, rows, self.one_in).unwrap();
assert_eq!(l.status,0,"attempt to divide by zero");
Law{matched:l.matched, words:l.words, pages:l.pages}""")
replace_body("hier","pub fn law(","crate::laser_lane::gb_hier_law(self.entities,self.trees,self.leaves).unwrap()")
replace_body("copies","pub fn moves(","crate::laser_lane::gb_moves(i,self.entities,self.percent,self.clustered).unwrap()")
replace_body("copies","pub fn cells(", """
(0..crate::laser_lane::gb_cells().unwrap()).map(|i|{
let p=|n|crate::laser_lane::gb_param(i,n).unwrap();
Cell{moving:Moving{entities:p(0),percent:p(1),clustered:p(2)!=0},rows:p(3) as usize,
cadence:[Cadence::None,Cadence::EveryTick,Cadence::EightHeld][p(4) as usize]}
}).collect()""")
replace_body("copies","pub fn law(", """
let m=self.moving;
let l=crate::laser_lane::gb_copy_law(m.entities,u32::try_from(self.rows).expect("page size exceeds K range"),m.percent,m.clustered,self.cadence!=Cadence::None).unwrap();
assert_eq!(l.status,0,"attempt to divide by zero");
Law{pages:l.pages,copied:l.copied,hashed:l.hashed}""")
p=src/"copies.rs"
s=p.read_text().replace("log: Vec<(u32, Placed, Stamp)>,","log: Vec<crate::laser_lane::GbSaved>,\n    state: crate::laser_lane::GbJournal,")
s=s.replace("self.log.clear();","""self.log.resize(entities,Default::default());
        self.whole.resize(self.count.len(),0);
        self.state=crate::laser_lane::gb_reset(&mut self.saved,&mut self.count).unwrap();""")
s=s.replace("self.whole.drain(..)","self.whole[..self.state.promoted as usize].iter().copied()")
s=s.replace("self.bytes += self.rows as u64 * WRITTEN;","")
s=s.replace("self.saved.clear();","").replace("self.count.clear();","")
p.write_text(s)
replace_body("copies","fn note(", """
let p=placed.pose;
let (t,q,s)=(p.translation,p.rotation,p.scale);
let old=crate::laser_lane::GbSaved{index,stamp:stamp.at,tx:t.x,ty:t.y,tz:t.z,qx:q.x,qy:q.y,qz:q.z,qw:q.w,sx:s.x,sy:s.y,sz:s.z};
self.state=crate::laser_lane::gb_record(&old,u32::try_from(self.rows).unwrap(),&self.state,
    &mut self.saved,&mut self.count,&mut self.log,&mut self.whole).unwrap();
assert_eq!(self.state.status,0);
self.bytes=self.state.bytes;""")
replace_body("joins","pub fn rows(","""
let v=crate::laser_lane::gb_rows(i).unwrap();
(A{x:v.x,rest:[0.5;3]},B{y:v.y,rest:[0.25;5]},C{z:v.z,rest:[2.;9]})""")
replace_body("copies","pub fn tick(&mut self) {","""
self.sim.step(1);
let op=crate::laser_lane::gb_capture(self.cadence as u32,u32::try_from(self.held.len()).expect("too many held checkpoints")).unwrap();
if op&1!=0 {self.held.clear();}
if op&2!=0 {self.held.push_back(self.sim.checkpoint());}
if op&4!=0 {self.held.pop_front();}""")
replace_body("joins","pub fn read(w:","""
let mut sum=0.;
for (_, (a,b,c)) in w.query::<(&A,&B,&C)>().iter(){
    sum=crate::laser_lane::gb_accumulate(sum,a.x,b.y,c.z).unwrap();
}
sum""")
replace_body("joins","pub fn read_each(","""
let mut sum=0.;
w.query::<(&A,&B,&C)>().for_each(|(a,b,c)|{
    sum=crate::laser_lane::gb_accumulate(sum,a.x,b.y,c.z).unwrap();
});
sum""")
replace_body("joins","pub fn read_packed(","""
let x:Vec<_>=a.iter().map(|v|v.x).collect();
let y:Vec<_>=b.iter().map(|v|v.y).collect();
let z:Vec<_>=c.iter().map(|v|v.z).collect();
let r=crate::laser_lane::gb_read_packed(&x,&y,&z).unwrap();
if r.status!=0 {let n=if r.status==1 {b.len()} else {c.len()};
    panic!("index out of bounds: the len is {n} but the index is {n}");}
r.total""")
replace_body("joins","pub fn write(w:","""
for (_, (a,b,mut c)) in w.query::<(&A,&B,&mut C)>().iter(){
    c.z=crate::laser_lane::gb_join_value(a.x,b.y).unwrap();
}""")
replace_body("joins","pub fn write_each(","""
w.query::<(&A,&B,&mut C)>().for_each(|(a,b,mut c)|{
    c.z=crate::laser_lane::gb_join_value(a.x,b.y).unwrap();
});""")
replace_body("joins","pub fn write_packed(","""
let x:Vec<_>=a.iter().map(|v|v.x).collect();
let y:Vec<_>=b.iter().map(|v|v.y).collect();
let mut z:Vec<_>=c.iter().map(|row|row.z).collect();
let status=crate::laser_lane::gb_write_packed(&x,&y,&mut z).unwrap();
for (slot,value) in c.iter_mut().zip(z){slot.z=value;}
if status!=0 {let n=if status==1 {b.len()} else {c.len()};
    panic!("index out of bounds: the len is {n} but the index is {n}");}""")
# World retains opaque entity handles. Only ten are needed at one time.
p=src/"hier.rs"
s=p.read_text()
a=s.index("        let at = |i: u32|")
b=s.index("        w.insert_resource(Movers",a)
s=s[:a]+"""
        let mut list=Vec::new();
        let mut tree=[None;10];
        for i in 0..g.entities {
            let op=crate::laser_lane::gb_forest(i,g.entities,g.trees,g.leaves).unwrap();
            if !op.valid {break;}
            let handle=w.spawn(Transform(Pose{
                translation:Vec3::new(op.x,0.,0.),
                rotation:Quat{x:0.,y:0.,z:op.z,w:op.w},
                scale:Vec3::ONE,
            }));
            tree[(i%10) as usize]=Some(handle);
            if op.parent!=u32::MAX {w.set_parent(handle,tree[(op.parent%10) as usize]).unwrap();}
            if op.close!=u32::MAX {w.set_parent(tree[(op.close%10) as usize].unwrap(),tree[0]).unwrap();}
            if op.mover {list.push(handle);}
        }
"""+s[b:]
s=s.replace("w.require_mut::<Transform>(*e).0.translation.y += 0.01;","""let mut t=w.require_mut::<Transform>(*e);
            t.0.translation.y=crate::laser_lane::gb_translate(t.0.translation.y).unwrap();""")
p.write_text(s)
replace_body("hier","pub fn measure(","""
let mut sim=Sim::new::<Forest>(grove,1,Identity::default()).unwrap();
let mut idle:Option<Sim>=None;
let mut op=crate::laser_lane::gb_profile(grove.entities,grove.trees,grove.leaves).unwrap();
while op.op!=0 {
    let mut elapsed=0.;
    let mut rows=0;
    match op.op {
        1=>sim.step(op.steps.into()),
        2=>sim.reset_counters(),
        3=>{sim.step(op.steps.into());rows=sim.counters().rows_propagated();}
        4|6=>{
            let w=if op.op==4 {&mut sim}else{idle.as_mut().unwrap()};
            let start=std::time::Instant::now();
            w.step(op.steps.into());
            elapsed=start.elapsed().as_nanos() as f64;
        }
        5=>idle=Some(Sim::new::<Idle>(grove,1,Identity::default()).unwrap()),
        _=>unreachable!(),
    }
    op=crate::laser_lane::gb_measured(&op,Counters::COUNTED,rows,elapsed).unwrap();
}
Row{grove,rows:op.rows,tick:op.tick,idle:op.idle}
""")
# The binary and the library share the one generated ABI. Only the
# optional early-return run supplies the supplemental binary test.
p=src/"lib.rs"
p.write_text(p.read_text().replace("mod laser_lane {","pub mod laser_lane {"))
p=src/"main.rs"
s=p.read_text()
a=s.index("        let same =")
b=s.index("        let ms =",a)
s=s[:a]+"""        let price=copy_time(&cell,&times);
        let base=baseline(&all,&price);
"""+s[b:]
s=s.replace("Vec<(Cell, copies::Times)>","Vec<k::GbCopyTime>").replace("all.push((cell, times));","all.push(price);")
s=s.replace("Vec<joins::Row>","Vec<k::GbJoinTime>").replace("rows.push(row);","rows.push(join_time(&row));")
a=s.index("    // One cell's times")
b=s.index('    println!("\\n## Bars',a)
s=s[:a]+"    let r=summary(&copied,&joined,big);\n"+s[b:]
s=s[:s.index("    let join = |rows:")]+s[s.index('    println!(\n        "- 64-row pages against'):]
for old,new in [
    ("added(1, true, 512)","r.clustered"),
    ("added(1, false, 512), added(1, false, 64)","r.wide, r.narrow"),
    ("journal(1, false, 512), journal(1, false, 64)","r.jwide, r.jnarrow"),
    ("added(100, true, 512), added(100, true, 64)","r.fullwide, r.fullnarrow"),
    ("journal(100, true, 512), journal(100, true, 64)","r.fulljwide, r.fulljnarrow"),
    ("wide.min(narrow)","r.best"),
    ("wide / narrow","r.ratio"),
    ("dearer(tick(100, true, 64, Cadence::EveryTick), tick(100, true, 512, Cadence::EveryTick))","r.dearer"),
    ("dearer(join(64, 1), join(512, 1))","r.every"),
    ("dearer(join(64, 4), join(512, 4))","r.quarter"),
    ("if reading <= bar","if k::gb_met(reading,bar).unwrap()"),
]:
    assert s.count(old)==1,old
    s=s.replace(old,new)
p.write_text(s+"\n"+(here/"oracle/adapter/prices.rs").read_text())
