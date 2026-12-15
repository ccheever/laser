"""Keep pinned types and host interfaces and replace individual implementation regions."""
from pathlib import Path
import os
base=Path(os.environ["CC_WORK"])/"adapter/engine/core-cost"
src=base/"src"
a=Path("oracle/adapter")
def read(name):return (src/(name+".rs")).read_text()
def save(name,text):(src/(name+".rs")).write_text(text)
def block(text,start,end,body=''):
    p=text.index(start)
    return text[:p]+body+'\n'+text[text.index(end,p+len(start)):]
def frag(name):return (a/(name+".rs.inc")).read_text()
k='mod k { include!(concat!(env!("CC_WORK"),"/abi/library.rs")); }\n'
save("lib",read("lib").replace("#![forbid(unsafe_code)]",k))
d=block(read('drive'),'pub fn present','fn settle')
d=block(d,'impl Op {','pub fn rows_fixture')
d=block(d,'pub fn cheapest','#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
d=d.replace('std::collections::BTreeSet<u32>','Vec<u32>').replace('ids.len()\n}', 'cc_changed(&ids,&mut vec![0;2*ids.len()+1]).unwrap() as usize\n}')
save('drive',d)
j=read('judge')
save('judge','use crate::drive::Op;\n'+j[j.index("pub const DECODE"):j.index("impl Reading")]+j[j.index("#[derive",j.index("fn floored")):j.index("pub fn rows_laws")]+j[j.index("pub const NOTES:"):j.index("/// Every failure of Notes")]+frag('judge'))
c=read('calibrate')
c=c.replace("if reads[i].input > bound_gross {","if crate::k::cc_calibrate(reads[0].input,envelopes[0],reads[i].input,envelopes[i]).unwrap()!=0 {")
c=c.replace("let why = law(growth, bound, None).err()?;","if crate::k::cc_layout(insns[0],insns[SIZES.iter().position(|&n|n==b).unwrap()]).unwrap()==0{return None;} let why = law(growth,bound,None).unwrap_err();")
c=c.replace("c.set(0)","c.set(crate::k::cc_capture(0,false,0,0).unwrap())").replace("c.get() + cost.instructions","crate::k::cc_capture(1,true,c.get(),cost.instructions).unwrap()").replace("space.width + 64","crate::k::cc_dirty(DIRTY_ALL,active,true,space.width).unwrap()")
save('calibrate',c)
save("classes",read("classes").replace("grid::coordinate(core.into(), reference.into())","[Class::Equal,Class::Unit,Class::Differs][crate::k::cc_grid(core.into(),reference.into()).unwrap() as usize]"))
save("notes",block(read('notes'),'pub fn list','const ONE:', '''pub fn list(n:usize,changed:bool)->Vec<u8>{
    let mut dst=vec![0;48*n+2];
    let len=crate::k::ec_bodies(n.try_into().unwrap(),changed as u32,&mut dst).unwrap();
    dst.truncate(len as usize); dst
}'''))
# The build script also calls the K source rewriter.
w=Path(os.environ['CC_WORK'])
(w/'klink.rs').write_text('#[link(name="ccost",kind="static")] unsafe extern "C" {}\n')
n=block(read('notes'),'fn listed','pub fn compare',frag('notes'))
n=n.replace('let Some(at) = self.held.iter().position(|(l, _)| l.ends_with(suffix)) else {','''let mut bytes=Vec::new();
        let ends:Vec<_>=self.held.iter().map(|(s,_)|{bytes.extend_from_slice(s.as_bytes());bytes.len() as u32}).collect();
        let slot=crate::k::cc_held(&bytes,&ends,suffix.as_bytes(),again).unwrap();
        let at=slot as u32 as usize;
        if slot==u64::MAX {''').replace('if !again {','if slot>>32==0 {')
n=block(n,'fn settle(&mut self)','pub fn open','''fn settle(&mut self){
        let (mut step,mut count,mut ok)=(0,0,true);
        let mut r=None;
        loop {
            step=crate::k::cc_notes(step,count,ok).unwrap();
            match step {
                1=>{count+=1;r=match self.e.take_revision(){Ok(v)=>v,Err(why)=>{self.note(format!("take refused: {why}"));None}};ok=r.is_some();}
                2=>if let Err(why)=self.scene.apply(r.as_ref().unwrap()){self.note(format!("scene refused: {why:?}"));ok=false;},
                3=>{let h=r.take().unwrap().header;let v=self.e.acknowledge(Acknowledgement::new(h.session,h.revision,h.generation));
                    if v!=Verdict::Accepted{self.note(format!("acknowledge: {v:?}"));}},
                4=>self.run.frames.push((self.scene.tables(),self.e.url())),
                5=>for w in self.e.take_work(){
                    let label=format!("{} {}",w.method,w.url);
                    self.note(format!("work {label} {}",String::from_utf8_lossy(&w.body)));
                    self.held.push((label,w.capability));
                },
                6=>{let n=self.e.take_cancelled().len();if n>0 {self.note(format!("cancelled {n}"));}},
                7=>self.note(format!("url {}",self.e.url())),
                _=>break
            }
        }
    }''')
save('notes',n)
d=block(read('drive'),'pub fn rows_op_with','fn keep_setup')
d=block(d,'pub fn repeat','fn finish')
d=block(d,'pub fn notes_turn','#[derive(Clone, Copy, Debug)]')
d=block(d,'pub fn consecutive','#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
save('drive',d[:d.index('/// A shown text')] + frag('drive'))
# Distinct Cargo units prevent reuse across identical package names and timestamps.
with (base/'Cargo.toml').open('a') as f:
    f.write('\n[features]\ndefault = ["k-adapter"]\nk-adapter = []\n')
c=block(read('classes'),'impl Identities','/// A scene',frag('classes'))
c=c.replace('pub struct Identities(BTreeMap<u32, u32>);','pub struct Identities(BTreeMap<u32, u32>, Vec<u64>);')
c=c.replace('fn normal(t:', 'fn normal(map: &mut [u64], t:').replace('normal(reference,','normal(&mut self.reference.1, reference,').replace('normal(core,','normal(&mut self.core.1, core,')
c=c.replace("mut Vec<String>);","mut Vec<String>, &'a mut [u64]);").replace("Rows(t, ids, &mut sides)","Rows(t, ids, &mut sides,map)").replace('format!("{row:?}"), self.1','format!("{row:?}"), self.3')
c=block(c,'fn renumber','/// The comparison', '''fn renumber(debug:&str,map:&mut[u64])->String{
    let mut dst=vec![0;debug.len()*3+1];
    let len=crate::k::cc_renumber(debug.as_bytes(),map,&mut dst).unwrap();
    assert_ne!(len,u32::MAX);
    dst.truncate(len as usize); String::from_utf8(dst).unwrap()
}''')
c=block(c,'let mut worst =','if worst.0', '''let coords=|n:&Normal|n.geometry.iter().map(|t|t.1).collect::<Vec<_>>();
        let answer=crate::k::cc_compare(&coords(&x),&coords(&y)).unwrap();
        let class=[Class::Equal,Class::Unit,Class::Differs][answer as u32 as usize];
        let worst=if class==Class::Equal{(class,String::new())}else{
            let i=(answer>>32) as usize;
            let (node,r)=x.geometry[i];let c=y.geometry[i].1;
            (class,format!("node {node}: core {c}, reference {r}"))
        };''')
c=block(c,'let u = 1. / 64.;','let points =','''let axis=|x,w|std::array::from_fn::<_,7,_>(|i|crate::k::cc_point(x,w,i as u32).unwrap());
        let xs=axis(x,w);let ys=axis(y,h);''')
save('classes',c)
