"""Trace call inputs in a disposable copy. No Rust answer comes from the probes."""
from pathlib import Path
import os
src=Path("host/src")
def edit(file,before,after):
    path=src/(file+".rs")
    code=path.read_text()
    assert code.count(before)==1,(file,before)
    path.write_text(code.replace(before,after))
def enter(file,start,code):
    edit(file,start,start+"\n"+code+"\n")

enter("lib","mod mutations;",Path(os.environ["H"]+"/oracle/observe.rs").read_text())
enter("lib","pub fn read(text: &str) -> (Self, &str) {","gh_input(0,10,0,0,0,text.as_bytes());")
enter("lib","bytes: &mut [u8]) -> Result<(), Refusal> {","gh_input(0,11,format as u64,0,0,bytes);")
enter("placement","-> Option<Placement> {","crate::gh_input(0,12,began.0,hz.get() as u64 | (k as u64)<<32,stamp.0,&[]);")
enter("anchors",") -> WorldAnchor {",'''let bytes:Vec<_>=world_pos.into_iter().chain(view_proj).chain(viewport).flat_map(f32::to_le_bytes).collect();
crate::gh_input(0,13,id.into(),0,0,&bytes);''')
enter("anchors","let anchors = world_anchors\n            .into_iter()",'''.inspect(|(id,pos)|{let bytes:Vec<_>=pos.iter().copied().chain(view_proj).chain(viewport).flat_map(f32::to_le_bytes).collect();crate::gh_input(0,18,frame_index,(*id).into(),0,&bytes)})''')
enter("view","-> Result<[u32; 2], Refusal> {","crate::gh_view(5,crate::ViewFacts{points:self.points,scale:self.scale,safe:self.safe});")
enter("scale","-> Result<(ViewFacts, [u32; 2]), Refusal> {","crate::gh_view(self as u64,facts);")
enter("scale","pub fn from_factor(factor: f32) -> Result<Self, Refusal> {","crate::gh_input(0,15,factor.to_bits().into(),0,0,&[]);")
edit("scale","pub const fn from_thermal","pub fn from_thermal")
enter("scale","from_thermal(thermal: Level) -> Self {","crate::gh_input(0,16,thermal as u64,0,0,&[]);")
enter("scale","-> std::num::NonZeroU32 {","crate::gh_input(0,17,memory as u64,thermal as u64,ceiling_hz.get().into(),&[]);")

enter("queue","pub struct InputQueue<E> {","trace:u64,")
enter("queue","fn default() -> Self {\n        Self {","trace:crate::gh_id(),")
enter("queue","pub fn restore(bytes: &[u8]) -> Result<Self, Refusal> {","let trace=crate::gh_id(); crate::gh_input(trace,7,0,0,0,bytes);")
enter("queue","let mut queue = Self::default();","queue.trace=trace;")
enter("queue","pub fn admit(&mut self, input: Input<'_, E>) -> Result<(), Refusal> {",'''match &input {
    Input::Device{at,..}=>crate::gh_input(self.trace,0,at.0,crate::gh_id(),0,&[]),
    Input::Post{at,text}=>crate::gh_input(self.trace,1,at.0,0,0,text.as_bytes()),
    Input::Focus{at,focused}=>crate::gh_input(self.trace,2+*focused as u8,at.0,0,0,&[]),
}''')
enter("queue","pub fn admit_released(&mut self, at: HostTime, event: E) -> Result<(), Refusal> {","crate::gh_input(self.trace,4,at.0,crate::gh_id(),0,&[]);")
enter("queue","pub fn snapshot(&mut self) -> Result<Vec<u8>, Refusal> {","crate::gh_input(self.trace,6,0,0,0,&[]);")
edit("queue","for (_, message) in &mut self.waiting {","let mut i=0; for (_,message) in self.waiting.iter_mut() {")
edit("queue","*released |= physical(event);","let flag=physical(event); crate::gh_input(self.trace,5,i as u64,flag as u64,0,&[]); i+=1; *released|=flag;")
# Log the callback that refused even if the host unwinds after a seeded fault.
enter("queue","mut stop: impl FnMut() -> bool,\n    ) -> Result<Counts, Failed> {",'''
struct Run(u64,u64,u64,u64);
impl Drop for Run {fn drop(&mut self){crate::gh_input(self.0,8,self.1,self.2,self.3,&[]);}}
let mut trace_run=Run(self.trace,began.0,hz.get() as u64 | (k as u64)<<32,0);''')
enter("queue","if let Err(why) = tick(offset, batch) {","trace_run.3=offset.into();")
enter("queue","if stop() {","trace_run.3=(offset as u64)<<32;")
enter("queue","pub fn occupancy(&self) -> Occupancy {","crate::gh_input(self.trace,9,0,0,0,&[]);")
enter("queue","pub fn is_empty(&self) -> bool {","crate::gh_input(self.trace,9,0,0,0,&[]);")

enter("record","pub struct Record<S> {","trace:u64,")
enter("record","fields: None,","trace:crate::gh_id(),")
enter("record","pub struct BoundedText {","chunks:Vec<u8>,")
enter("record","fn write_str(&mut self, s: &str) -> std::fmt::Result {",'''
self.chunks.extend((s.len() as u32).to_le_bytes());self.chunks.extend(s.as_bytes());''')
enter("record","pub fn whole(&mut self) {","crate::gh_input(self.trace,20,0,0,0,&[]);")
enter("record","if self.fields.as_ref() == Some(&fields) {","crate::gh_input(self.trace,21,0,0,0,publication.as_bytes());")
edit("record","if json(&mut stage).is_err() || stage.full {",'''
let failed=json(&mut stage).is_err();
let mut data=publication.as_bytes().to_vec();
data.extend(&stage.chunks);
crate::gh_input(self.trace,21,1,failed as u64,publication.len() as u64,&data);
if failed || stage.full {''')
# The independent ledger fixture has no library calls. Record its own inputs.
f="../tests/stamps/mod"
enter(f,"pub struct Stamps {","trace: u64,")
enter(f,"impl Stamps {",'''
fn log(&mut self, op:u8, a:u64, b:u64, c:u64) {
    if self.trace==0 {self.trace=exact_game_host::gh_id();}
    exact_game_host::gh_input(self.trace,op,a,b,c,&[]);
}''')
enter(f,"pub fn admitted(&mut self, n: usize) {",'''
for i in 0..n {self.log(30,self.accepted[i].0,0,0);}''')
enter(f,"pub fn picture(&mut self, id: SubmissionId, generation: u32) {","self.log(31,id.0,generation as u64,0);")
enter(f,"    ) -> bool {","self.log(32,id.0,shown.map_or(0,|t|t.0),shown.is_some() as u64 | (carry as u64)<<1);")
enter(f,"pub fn retire(&mut self) {","self.log(33,0,0,0);")
