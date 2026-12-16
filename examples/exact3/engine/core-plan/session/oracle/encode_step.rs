use exact_plan::Value;
use exact_core_eval::ResourcePart;
use std::cell::Cell;
struct Plan { resources:Vec<()>, mutations:Vec<()>, pages:u64 }
impl Plan {
    fn pagination(&self,id:exact_plan::ResourcesId)->Option<()> {
        (self.pages&(1<<id.0)!=0).then_some(())
    }
}
struct Options { omit_cached_resources_seed:bool }
struct Book;
impl Book {
    fn cell(&self,i:usize,part:ResourcePart)->usize {
        i*4+match part {
            ResourcePart::Value=>0,ResourcePart::Pending=>1,ResourcePart::Failed=>2,
            ResourcePart::Current=>3,_=>unreachable!(),
        }
    }
    fn canonical_encode(&self,omit:bool,_:&mut Vec<u8>)->u64 {1+u64::from(omit)}
}
struct Slot {value:Value}
struct Slots { table:Vec<Slot>,log:Cell<u64> }
impl std::ops::Index<usize> for Slots {
    type Output=Slot;
    fn index(&self,i:usize)->&Slot {
        self.log.set(self.log.get()*32+i as u64+1);
        &self.table[i]
    }
}
struct Graph { slots:Slots }
struct State { graph:Graph, mutation_start:usize,data:Option<Book> }
fn case<const DATA:bool>(mask:u64,values:u64){
    let p=Plan{resources:vec![();(mask>>3&3) as usize],mutations:vec![();(mask>>5&3) as usize],pages:mask>>7};
    let options=Options{omit_cached_resources_seed:mask&4!=0};
    let mut table=Vec::new();
    for i in 0..12 {
        let bit=values&(1<<i)!=0;
        let value=if i==9||i==11 {
            if bit {Value::some(Value::Unit)}else{Value::NONE}
        }else{Value::Bool(bit)};
        table.push(Slot{value});
    }
    let slots=Slots{table,log:Cell::new(0)};
    let state=State{graph:Graph{slots},mutation_start:8,data:(mask&2!=0).then_some(Book)};
    let mut ticket_map=0;
    let mut bytes=Vec::new();
    let mut work=0;
    let out=&mut bytes;
    let work_items=&mut work;
    include!("original_encode_step.rs");
    let mut result=[0;10];
    result[0]=bytes.len() as u64;
    result[1]=work;
    result[2]=state.graph.slots.log.get();
    result[3]=ticket_map;
    for (i,&byte) in bytes.iter().enumerate(){result[4+i/8]|=(byte as u64)<<(8*(i%8));}
    super::record(&format!("encode_step_{}",mask/32),224,"",&[],&[mask,values],0,&result);
}
pub fn cases(){
    let mut seed=0x9fe205721418_u64;
    for mask in 0..512 {
        if mask>>3&3==3 || mask>>5&3==3 {continue;}
        for _ in 0..6 {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let bits=seed>>52;
            if mask&1==0 {case::<false>(mask,bits)}else{case::<true>(mask,bits)}
        }
    }
}
