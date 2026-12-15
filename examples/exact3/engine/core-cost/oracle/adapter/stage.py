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
c=c.replace("c.set(0)","c.set(crate::k::cc_capture(0,false,0,0).unwrap())").replace("c.get() + cost.instructions","crate::k::cc_capture_mode(cfg!(debug_assertions),1,true,c.get(),cost.instructions).unwrap()").replace("space.width + 64","crate::k::cc_dirty_mode(cfg!(debug_assertions),DIRTY_ALL,active,true,space.width).unwrap()")
save('calibrate',c)
save("classes",read("classes").replace("grid::coordinate(core.into(), reference.into())","[Class::Equal,Class::Unit,Class::Differs][crate::k::cc_grid(core.into(),reference.into()).unwrap() as usize]"))
save("notes",block(read('notes'),'pub fn list','const ONE:', '''pub fn list(n:usize,changed:bool)->Vec<u8>{
    let mut dst=vec![0;48*n+2];
    let len=crate::k::ec_bodies(n.try_into().unwrap(),changed as u32,&mut dst).unwrap();
    assert_ne!(len,u32::MAX); dst.truncate(len as usize); dst
}'''))
# The build script also calls the K source rewriter.
w=Path(os.environ['CC_WORK'])
(w/'klink.rs').write_text('#[link(name="ccost",kind="static")] unsafe extern "C" {}\n')
n=block(read('notes'),'fn listed','pub fn compare',frag('notes'))
n=n.replace('let Some(at) = self.held.iter().position(|(l, _)| l.ends_with(suffix)) else {','''let mut bytes=Vec::new();
        let ends:Vec<_>=self.held.iter().map(|(s,_)|{bytes.extend_from_slice(s.as_bytes());u32::try_from(bytes.len()).unwrap()}).collect();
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
n=block(n,'fn event(', '/// Answers the oldest',frag('event'))
save('notes',n)
d=block(read('drive'),'pub fn rows_op_with','fn keep_setup')
d=block(d,'pub fn repeat','fn finish')
d=block(d,'pub fn notes_turn','#[derive(Clone, Copy, Debug)]')
d=block(d,'pub fn consecutive','#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
save('drive',d[:d.index('/// A shown text')] + frag('drive'))
# Distinct Cargo units prevent reuse across identical package names and timestamps.
with (base/'Cargo.toml').open('a') as f:
    f.write('\n[features]\ndefault = ["k-adapter"]\nk-adapter = []\nbypass = []\nbypass-build = []\nbypass-source = []\n')
c=block(read('classes'),'impl Identities','/// A scene',frag('classes'))
# Retain a single K table across frames. The K table API borrows its
# backing slice mutably even on lookup. Lend each subject once per pass.
c=c.replace('use std::collections::BTreeMap;', '')
c=c.replace('pub struct Identities(BTreeMap<u32, u32>);',
            'pub struct Identities { map: Vec<u64>, history: Vec<u32> }')
c=block(c,'fn normal(', 'let mut n = Normal', """fn normal(t:&Tables, order:&[u32], ids:&mut [u64])->Normal {
    let mut items=vec![0;t.items.len()*4];
    for (i,item) in t.items.iter().enumerate() {
        let added=crate::k::base_map64(&mut items,item.node.node.into(),1,i.try_into().unwrap()).unwrap();
        assert_eq!(added,0x200000000);
    }
    let mut id=|raw:u32|lookup(ids,raw).unwrap_or(0);
    """)
c=c.replace('let item = items[&raw];','let item = &t.items[lookup(&mut items,raw).unwrap() as usize];')
c=c.replace("&'a BTreeMap<u32, u32>", "&'a mut [u64]").replace("self.1.get(&(*key as u32)).copied()", "lookup(self.1,*key as u32)")
c=c.replace('&self.reference.0','&mut self.reference.map').replace('&self.core.0','&mut self.core.map')
c=block(c,'fn renumber','/// The comparison', """fn renumber(debug:&str,map:&mut[u64])->String{
    let mut dst=vec![0;debug.len()*3+1];
    let len=crate::k::cc_renumber(debug.as_bytes(),map,&mut dst).unwrap();
    assert_ne!(len,u32::MAX);
    dst.truncate(len as usize); String::from_utf8(dst).unwrap()
}""")
c=block(c,'fn hits(&self,','for (control, points)', """fn hits(&mut self, reference:&Tables,core:&Tables)->Option<String>{
    let a=applied(reference);
    let b=applied(core);
    for first in [true,false] {
        let (name,snapshot,ids,other,other_ids)=if first {
            ("reference",&a,&mut self.reference.map,&b,&mut self.core.map)
        } else {
            ("core",&b,&mut self.core.map,&a,&mut self.reference.map)
        };
        """)
c=c.replace('ids: &BTreeMap<u32, u32>','ids: &mut [u64]').replace('ids[&node]', 'lookup(ids,node).unwrap()')
c=c.replace('ids.get(&n).copied()', 'lookup(ids,n)')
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
lib=read("lib").replace('mod k {','pub mod k {').replace('plan, 7, host()', 'plan, crate::k::cc_session(false).unwrap(), host()')
lib=lib.replace('viewport: VIEWPORT,','''viewport: Viewport{
            width:k::cc_viewport(0,VIEWPORT.font).unwrap(),
            height:k::cc_viewport(1,VIEWPORT.font).unwrap(),
            font:k::cc_viewport(2,VIEWPORT.font).unwrap()},''')
lib=block(lib,'out.extend(text.split','    out\n}', '''let mut triples=vec![0;text.len()*3];
        let n=k::cc_counter(text.as_bytes(),&mut triples).unwrap();
        for row in triples[..n as usize*3].chunks_exact(3){
            let start=row[0] as usize;
            out.push((format!("{group}.{}", &text[start..start+row[1] as usize]),row[2]));
        }
    }''')
save("lib",lib)
# Only the const-generic layout factory and embedded files are selected
# at staging. All non-constant decisions cross the runtime ABI.
import subprocess
subprocess.run(["rustc","--edition","2021","--crate-name","bindings",a/"bindings.rs.inc",
                "-L",w,"-l","static=ccost","-o",w/"bindings"],check=True)
recipes=subprocess.check_output([w/"bindings"],text=True).splitlines()
factories=[None,"driver_all_without_inline","driver_flex_without_inline",
           "driver_flex_buttons_without_inline","driver_block_with_inline"]
for i,example in enumerate(["hello_core","hello_core_all","hello_core_flex","hello_core_flex_buttons",
                             "hello_core_inline","rows_core","notes_core"]):
    stem,tag=recipes[i].split()
    layout=factories[int(tag)]
    links=f'include!(concat!(env!("OUT_DIR"),"/{stem}.links.rs"))'
    if layout:links='exact_core_plan::Links {layout:Some(exact_core_layout::'+layout+'), ..'+links+'}'
    (base/'examples'/(example+'.rs')).write_text(f'const WHICH:u32={i};\nconst LINKS:exact_core_plan::Links={links};\n'+frag('example').replace('PLAN_PATH',f'"/{stem}.plan"'))
c=block(read('classes'),'if let Some((i, (l, r)))','if x.lines.len()', '''if let Some(i)=difference(&x.lines,&y.lines){
            return (Class::Differs,format!("line {i}: {} | {}",x.lines[i],y.lines[i]));
        }''').replace('sides.sort();','sort(&mut sides);')
save('classes',c)
n=block(read('notes'),'for (i, (a, b))','if reference.lines.len()', '''if let Some(i)=crate::classes::difference(&reference.lines,&core.lines){
        return Err(format!("line {i}: {} | core {}",reference.lines[i],core.lines[i]));
    }''')
save('notes',n.replace('t.sort();','crate::classes::sort(&mut t);'))
save('drive',read('drive').replace('t.sort();','crate::classes::sort(&mut t);'))
d=read('drive').replace('if COUNTER {','if cc_meter(COUNTER,false).unwrap()==1 {').replace('        COUNTER,','        cc_meter(COUNTER,true).unwrap()==1,')
d=block(d,'assert_eq!(w.len(), 1','w.capability','''let (m,u)=w.last().map(|x|(x.method.as_bytes(),x.url.as_bytes())).unwrap_or_default();
    match cc_work(w.len() as u32,m,method.as_bytes(),u,suffix.as_bytes()).unwrap(){
        0=>{}, 1=>panic!("expected one {method} {suffix}"), 2=>panic!("wrong method"), _=>panic!("{}",w[0].url)
    }
    let w=w.pop().unwrap();
    ''')
save('drive',d)
c=block(read('calibrate'),'if iter >= 2','    best as f64','''best=crate::k::cc_decoder_sample(iter,best,cost.instructions).unwrap();
    }''')
save('calibrate',c)
save("lib",read("lib").replace('pub mod k { include!', '''#[cfg(feature="bypass")]
pub mod k { include!(concat!(env!("CC_WORK"),"/no_calls.rs")); }
#[cfg(not(feature="bypass"))]
pub mod k { include!'''))
c=block(read('calibrate'),'let raw_diffs:', '    println!("CAL', '''let value=|field,i:usize|crate::k::cc_calibration_value(field,reads[0].input,envelopes[0],reads[i].input,envelopes[i],reads[i].bytes as u64).unwrap();
    let raw_diffs:Vec<_>=(0..4).map(|i|value(0,i)).collect();
    let rates:Vec<_>=(0..4).map(|i|value(1,i)).collect();''')
c=c.replace('let base_res = raw_diffs[0].max(4.);','let base_res=value(2,0);')
c=block(c,'let bound_gross =','if crate::k::cc_calibrate','let growth=value(3,i);')
c=block(c,'let mut v: Vec<f64>', '    let judged', '''let v:Vec<_>=insns.iter().enumerate().map(|(i,&x)|crate::k::cc_calibration_value(if i==0{4}else{5},0.,0.,x,0.,0).unwrap()).collect();''')
c=c.replace('use exact_engine_cost::law;', '').replace('if let Err(why) = law(growth, FLAT, None) {','{ let why=crate::judge::why(growth,FLAT);').replace('let why = law(growth,bound,None).unwrap_err();','let why=crate::judge::why(growth,bound);')
save('calibrate',c)
c=block(read('classes'),'let mut origin =','let mut out = vec![];', 'let origin=origins(&tables);')
c=c.replace('for item in &tables.items {','for (i,item) in tables.items.iter().enumerate() {').replace('origin[&node]','(origin[2*i],origin[2*i+1])')
save('classes',c)
c=read('calibrate')
c=c.replace('if DIRTY_ALL {','if crate::k::cc_instrument(0,DIRTY_ALL,false,root_space.is_some(),false,0).unwrap()==1 {',1)
c=c.replace('if DIRTY_ALL {','if crate::k::cc_instrument(1,DIRTY_ALL,false,true,false,0).unwrap()==1 {')
c=c.replace('if DIRTY_ALL && active {','if crate::k::cc_instrument(2,DIRTY_ALL,active,self.root.is_some(),false,0).unwrap()==2 {')
c=c.replace('if !self.active {','if crate::k::cc_instrument(3,false,self.active,false,cfg!(target_os="macos"),0).unwrap()==0 {')
c=c.replace('for iter in 0..9 {','for iter in (0u32..).take_while(|&i|crate::k::cc_instrument(4,false,false,false,true,i).unwrap()==4) {')
save('calibrate',c)
lib=block(read('lib'),'pub fn notes_plan()', '/// Every named work', '''pub fn notes_plan()->Vec<u8>{compiled(true)}
pub fn hello_plan()->Vec<u8>{compiled(false)}
fn compiled(notes:bool)->Vec<u8>{
    let mut path=[0;64];
    let request=k::cc_compile(notes,0,true,&mut path).unwrap();
    assert_eq!(request&255,1);
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let result=contract::compile_path(&root.join(std::str::from_utf8(&path[..(request>>8) as usize]).unwrap()));
    let step=k::cc_compile(notes,1,result.is_ok(),&mut path).unwrap();
    let plan=result.unwrap();
    assert_eq!(step,2);
    plan.encode()
}''')
lib=lib[:lib.index('    after\n',lib.index('pub fn delta'))]+'''    let mut names=vec![];
    let ends:Vec<_>=after.iter().map(|(key,_)|{
        names.extend_from_slice(key.as_bytes());
        names.len().try_into().unwrap()
    }).collect();
    let values=|v:&[(String,u64)]|v.iter().map(|x|x.1).collect::<Vec<_>>();
    let mut dst=vec![0;after.len()*2];
    let used=k::cc_deltas_mode(cfg!(debug_assertions),&names,&ends,&values(before),&values(after),&mut dst).unwrap();
    assert!(used!=u32::MAX-1,"attempt to subtract with overflow");
    assert_ne!(used,u32::MAX);
    dst[..used as usize].chunks_exact(2).map(|p|(after[p[0] as usize].0.clone(),p[1] as i64)).collect()
}
'''
save('lib',lib.replace('        for row in triples','        assert_ne!(n,u32::MAX);\n        for row in triples'))
# The coordinate classifier is private to classes. Keep only the public enum.
save('classes/grid', read('classes/grid').split('/// The ledgers')[0])
# Keep the &'static str interface. Each immutable name is interned once.
d=read('drive')
d=block(d,"    pub fn name(self) -> &'static str", 'use crate::k::*;', '''    pub fn name(self) -> &'static str {
        static NAMES: std::sync::OnceLock<[String;7]>=std::sync::OnceLock::new();
        &NAMES.get_or_init(||std::array::from_fn(|i|{
            let mut dst=[0;64];
            let n=crate::k::cc_subject_name(true,i as u32,&mut dst).unwrap();
            std::str::from_utf8(&dst[..n as usize]).unwrap().strip_prefix("notes-").unwrap().into()
        }))[self as usize]
    }
}''')
d=d.replace('Consecutive::Type => "notes-type".into(),','''Consecutive::Type => {
        let mut d=[0;64];
        let n=cc_name(0,10,0,n.try_into().unwrap(),&mut d).unwrap();
        String::from_utf8(d[..n as usize].to_vec()).unwrap()
    },''')
d=d.replace('if sorted(a) != sorted(b) || a.url != b.url {','''if a.texts.len()!=b.texts.len() || crate::classes::difference(&sorted(a),&sorted(b)).is_some()
        || base_compare(a.url.as_bytes(),b.url.as_bytes()).unwrap()!=0 {''')
save('drive',d.replace('if x.1 != y.1 {','if base_compare(x.1.as_bytes(),y.1.as_bytes()).unwrap()!=0 {'))
n=read('notes').replace('if x.1 != y.1 {','if crate::k::base_compare(x.1.as_bytes(),y.1.as_bytes()).unwrap()!=0 {')
n=block(n,'const ONE:', '/// Every schedule')
save('notes',n.replace('use serde_json::json;', ''))
d=block(read('drive'),'    use crate::classes::{Class, Frames};','    let sorted =', '''    let (a,b)=(reference,core);
    let worst=crate::classes::frames(&a.frames,&b.frames)?;''')
d=block(d,'    e.turns(from).iter().rev().find_map','/// Repeats', '''    let records=e.turns(from);
    let values:Vec<_>=records.iter().map(|t|match &t.cause{
        Cause::Event(Event::Scroll{position:Some(p),..})=>Some(p.offset),
        _=>None,
    }).collect();
    let flags:Vec<_>=values.iter().map(|v|u8::from(v.is_some())).collect();
    values.get(cc_position(&flags).unwrap() as usize).copied().flatten()
}''')
save('drive',d.replace('use serde_json::json;',''))
n=read('notes')
save('notes',n[:n.index('    if reference.frames.len()')]+'''    crate::classes::frames(&reference.frames,&core.frames)
}
''')

# The build script has a separate Rust module graph. Runtime rewrites use
# the same binding module as every other public call.
sources=read("sources")
save("build_sources",sources.replace('    include!(concat!(env!("CC_WORK"), "/abi/library.rs"));', """
    #[cfg(feature="bypass-build")]
    include!(concat!(env!("CC_WORK"), "/no_build.rs"));
    #[cfg(feature="bypass-source")]
    include!(concat!(env!("CC_WORK"), "/no_source.rs"));
    #[cfg(not(any(feature="bypass-build",feature="bypass-source")))]
    include!(concat!(env!("CC_WORK"), "/abi/library.rs"));"""))
save("sources",block(sources,"pub(crate) mod k", "pub(crate) fn edit", "pub(crate) use crate::k;"))
