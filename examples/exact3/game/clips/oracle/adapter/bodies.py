dependents=["exact-game-asset-bake"]
replace_body("library","fn hash(","crate::laser_lane::gcx_id(name.as_bytes()).unwrap()")
replace_body("play","pub(crate) fn fraction(","crate::laser_lane::gcx_fraction(phase).unwrap()")
replace_body("play","pub fn done(self,","crate::laser_lane::gcx_done(self.pos,end,mode as u32,ahead,self.crossed).unwrap()")
replace_body("play","pub fn after(self,", """
let r=crate::laser_lane::gcx_after(self.pos,end,mode as u32,ahead,self.back,self.crossed,d as u64,(d>>64) as u64).unwrap();
Run{pos:r.pos,back:r.back,crossed:r.crossed}""")
replace_body("play","pub(crate) fn ahead(","""
let r=self.run(clip);
crate::laser_lane::gcx_frame_at(clip.length(),r.pos as u32,self.mode as u32,r.back,r.crossed,self.rate,phase).unwrap()""")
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
