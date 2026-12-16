use exact_plan::Value;
use exact_core_eval::ResourcePart;

struct Row { name:usize }
struct Plan { resources:Vec<Row>, masks:[u64;3] }
impl Plan {
    fn str(&self,id:usize)->&str { ["a","b","c"][id] }
    fn pagination(&self,id:exact_plan::ResourcesId)->Option<()> {
        (self.masks[id.0 as usize]&2!=0).then_some(())
    }
}
enum FailureTarget { Head(usize),Tail(usize) }
struct Book { masks:[u64;3], readers:Vec<usize> }
impl Book {
    fn failure_readers(&self)->&[usize] { &self.readers }
    fn failure_message(&self,index:usize)->Option<&str> {
        (self.masks[index]&16!=0).then_some("book")
    }
    fn cell(&self,index:usize,part:ResourcePart)->usize {
        index*3+match part {
            ResourcePart::Failed=>0,
            ResourcePart::FailedMore=>1,
            ResourcePart::FailureMore=>2,
            _=>unreachable!(),
        }
    }
}
struct Slot { value:Value }
struct Graph { slots:Vec<Slot> }
struct State { graph:Graph, data:Option<Book>, mutation_start:usize }
struct Session<const DATA:bool,const SELECT:u32> { plan:Plan,state:Option<State> }
include!("original_failure_step.rs");

fn code(s:&str)->u64 {
    match s {"head"=>1,"book"=>2,"tail"=>3,"failed"=>4,_=>unreachable!()}
}
fn detail(tag:u64,label:&str)->Value {
    match tag&3 {
        0=>Value::NONE,
        1=>Value::some(Value::str(label)),
        2=>Value::some(Value::record(vec![Value::str(label),Value::Bool(true)])),
        _=>Value::some(Value::record(vec![Value::Unit,Value::str(label)])),
    }
}
fn case<const DATA:bool,const SELECT:u32>(seed:u64, flags:u64) {
    let count=(flags>>3&3) as usize;
    let index=(flags>>5&3) as usize;
    let masks=[seed,(seed*37+91)&511,(seed*71+53)&511];
    let mut slots=Vec::new();
    let mut readers=Vec::new();
    for (i,&m) in masks.iter().enumerate() {
        slots.push(Slot{value:Value::Bool(m&1!=0)});
        slots.push(Slot{value:Value::Bool(m&4!=0)});
        slots.push(Slot{value:detail(m>>7,"tail")});
        if m&8!=0 { readers.push(i); }
    }
    for &i in &readers { slots.push(Slot{value:detail(masks[i]>>5,"head")}); }
    let book=Book{masks,readers};
    let plan=Plan{resources:(0..count).map(|name|Row{name}).collect(),masks};
    let state=State{mutation_start:slots.len(),graph:Graph{slots},data:(flags&4!=0).then_some(book)};
    let session=Session::<DATA,SELECT>{plan,state:(flags&2!=0).then_some(state)};
    let mut out=[0;3];
    if let Some((target,m))=session.failed_resource(index) {
        let kind=match target {
            FailureTarget::Head(i)=>{assert_eq!(i,index);out[1]=code(m);1}
            FailureTarget::Tail(i)=>{assert_eq!(i,index);2}
        };
        out[0]=kind*8+code(m);
    }
    for (name,m) in session.failed_resources(){
        let i=match name.as_str() {"a"=>1,"b"=>2,"c"=>3,_=>unreachable!()};
        out[2]=out[2]*32+i*8+code(&m);
    }
    super::record(&format!("failure_step_{}_{}",SELECT,seed/64),220,"",&masks,&[flags,SELECT as u64],0,&out);
}
pub fn cases(){
    for seed in 0..512 {
        for index in 0..3 {
            let flags=31+index*32;
            case::<true,0>(seed,flags);
            case::<true,{exact_core_plan::PAGINATED}>(seed,flags);
        }
    }
    for flags in 0..128 {
        if flags&1!=0 {case::<true,{exact_core_plan::PAGINATED}>(511,flags)}
        else {case::<false,0>(511,flags)}
    }
}
