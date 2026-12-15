dependents=[]  # No Cargo member depends on the measurement crate.
replace_body("lib","pub fn scramble(","crate::laser_lane::gb_scramble(i).unwrap()")
replace_body("lib","pub fn least(", """
let mut best = f64::INFINITY;
for _ in 0..runs {
    let start = std::time::Instant::now();
    run();
    best = crate::laser_lane::gb_least(&[best, start.elapsed().as_nanos() as f64]).unwrap();
}
best""")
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
