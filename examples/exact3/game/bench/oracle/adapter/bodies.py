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
let l=crate::laser_lane::gb_copy_law(m.entities,self.rows as u32,m.percent,m.clustered,self.cadence!=Cadence::None).unwrap();
Law{pages:l.pages,copied:l.copied,hashed:l.hashed}""")
replace_body("copies","fn note(", """
let action=crate::laser_lane::gb_note(index,self.rows as u32,&mut self.saved,&mut self.count).unwrap();
assert!(action<3);
if action>0 { self.log.push((index,*placed,*stamp)); self.bytes+=WRITTEN; }
if action==2 {self.whole.push(index/self.rows as u32);}""")
replace_body("joins","pub fn rows(","""
let v=crate::laser_lane::gb_rows(i).unwrap();
(A{x:v.x,rest:[0.5;3]},B{y:v.y,rest:[0.25;5]},C{z:v.z,rest:[2.;9]})""")
replace_body("copies","pub fn tick(&mut self) {","""
self.sim.step(1);
let op=crate::laser_lane::gb_capture(self.cadence as u32,self.held.len() as u32).unwrap();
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
crate::laser_lane::gb_read_packed(&x,&y,&z).unwrap()""")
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
let mut z=vec![0.;a.len()];
assert!(crate::laser_lane::gb_write_packed(&x,&y,&mut z).unwrap());
for (slot,value) in c.iter_mut().zip(z){slot.z=value;}""")
