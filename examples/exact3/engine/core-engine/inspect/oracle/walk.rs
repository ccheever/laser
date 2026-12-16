// Feed identical ordered reader loans to the original generic visitor
// and to the K driver. A stale generation makes a whole branch unreadable.
use super::k;
use std::cell::Cell;
mod exact_core {#[derive(Clone,Copy)] pub struct SlotId {pub slot:u32,pub generation:u32}}
mod exact_core_plan {pub mod lists {pub const VIEW:u32=99;}}
use exact_core::SlotId;
type Node=u32;
type SelectionMount=(Mounted,Option<Node>);
#[derive(PartialEq,Debug)]
struct Mounted {use_id:Option<u32>,site:u64,keys:Option<Vec<String>>,node:Option<u32>,test_id:Option<String>}
struct Dev {visits:Cell<usize>}
struct Inspect {dev:Option<Dev>}
enum StringProperty {TestId}
struct Properties;
impl Properties {fn owned(&self,_:StringProperty)->Result<Option<String>,()>{Ok(None)}}
struct Row {properties:Properties,declaration:u32,number:Option<Node>,children:Vec<SlotId>}
struct Reader {rows:Vec<Row>}
struct Order<'a>(&'a [SlotId]);
impl Order<'_>{
    fn len(&self)->usize{self.0.len()}
    fn get(&self,i:usize)->Option<SlotId>{self.0.get(i).copied()}
}
impl Reader {
    fn core(&self)->&Self{self}
    fn reader(&self)->&Self{self}
    fn get(&self,id:SlotId)->Option<&Row>{(id.generation!=0).then(||&self.rows[id.slot as usize])}
    fn number(&self,id:SlotId)->Option<Node>{self.get(id)?.number}
    fn child_order(&self,id:SlotId)->Order<'_>{Order(&self.get(id).unwrap().children)}
}
struct Sites {roots:Vec<SlotId>}
impl Sites {
    fn site<'a>(&self,r:&'a Reader,id:SlotId)->Option<((),&'a Row)>{
        r.get(id).filter(|row|row.declaration!=0).map(|row|((),row))
    }
}
struct Numbers(Vec<Option<Node>>);
impl Numbers{fn held(&self,id:SlotId)->Option<Node>{self.0[id.slot as usize]}}
struct View {sites:Sites,numbers:Numbers}
struct Engine {shell:k::CeEngine,inspect:Inspect,session:Option<Reader>,view:View}
fn row_keys_for(_:&Reader,_:SlotId)->Vec<String>{Vec::new()}
fn use_id_for(_:&Reader,id:SlotId)->Option<u32>{Some(id.slot)}
pub fn sweep()->usize{
    let mut seed=0x9abbdef23u64;
    let mut rand=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); seed>>16};
    let mut count=0;
    for case in 0..4096 {
        let mut rows:Vec<Row>=Vec::new();
        let mut roots=Vec::new();
        let mut held=Vec::new();
        let n=if case==4095{4096}else{rand()%32};
        for i in 0..n {
            let x=rand();
            let id=SlotId{slot:i as u32,generation:if x%13==0 && case!=4095{0}else{u32::MAX}};
            if i==0 || (x%5==0 && case!=4095) {roots.push(id)}
            else {let p=if case==4095{i-1}else{rand()%i};rows[p as usize].children.push(id)}
            held.push((x&1!=0).then_some((x>>12) as u32));
            let declaration=[0,99,1,2,3][(x>>2) as usize%5];
            rows.push(Row{properties:Properties,declaration,number:(x&2!=0).then_some(x as u32),children:Vec::new()});
        }
        let e=Engine{shell:k::CeEngine{session:1,..Default::default()},inspect:Inspect{dev:Some(Dev{visits:Cell::new(0)})},session:Some(Reader{rows}),
            view:View{sites:Sites{roots},numbers:Numbers(held)}};
        let visits=&e.inspect.dev.as_ref().unwrap().visits;
        for mode in 0..4 {
            let sites=[1,3];
            let keep=|site|mode!=2 || sites.contains(&site);
            visits.set(7);
            let stock=if mode==1{e.mounts::<true,_>(keep,|m,p|(m,p))}else{e.mounts::<false,_>(keep,|m,p|(m,p))};
            let expected=visits.replace(7);
            assert_eq!(stock,e.inspect_mounts(mode,&sites),"case {case}, mode {mode}");
            assert_eq!(expected,visits.get(),"case {case}, mode {mode}");
            count+=1;
        }
    }
    count
}
