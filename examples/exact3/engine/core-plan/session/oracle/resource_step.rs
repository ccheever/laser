use std::cell::Cell;
use exact_plan::Value as Scalar;
thread_local! { static LOG:Cell<[u64;4]>=const {Cell::new([0;4])}; }
fn hit(i:usize){
    let mut a=LOG.get();a[i]+=1;LOG.set(a);
}
struct Row{source:u32,ty:u32}
struct Plan{resources:Vec<Row>}
impl Plan {
    fn str(&self,_:u32)->&str{hit(0);"β"}
}
struct Value(u64,bool);
impl Value {
    fn conforms(&self,_:&Plan,_:u32)->bool{hit(3);self.1}
}
fn equivalent(a:&Value,b:&Value)->bool{
    hit(1);
    exact_core_eval::equivalent(&Scalar::Number(f64::from_bits(a.0)),&Scalar::Number(f64::from_bits(b.0)))
}
struct TerminalCarry{old_plan:(),settled_resources:Vec<(String,Vec<Value>,u32,Value)>}
fn types_compatible(_:&(),a:u32,_:&Plan,b:u32)->bool{hit(2);a==b}
include!("original_resource.rs");
pub(super) fn cases(){
    let p=Plan{resources:vec![Row{source:0,ty:0}]};
    let variants=[0u32,1,2,4,8,16,32,48,3,7,9,24,36,64,128,192];
    for i in 0..4128usize {
        let mask=[variants[i%16],variants[(i>>4)%16],variants[(i>>8)%16]];
        let rows=if i<4096 {3}else{i%4};
        let count=if i<4096{2}else{(i/4)%3};
        let id=usize::from(i>=4112);
        let mut carry=TerminalCarry{old_plan:(),settled_resources:Vec::new()};
        let mut key=Vec::new();
        for (j,&bits) in mask.iter().take(rows).enumerate(){
            let name=if bits&1!=0{"βx"}else if bits&64!=0{"δ"}else{"β"};
            let values=[if bits&4==0{0}else{1<<63},0x7ff8000000000031 ^ u64::from(bits&8)];
            let n=if bits&2!=0{(count+1)%3}else{count};
            let args=values[..n].iter().map(|&v|Value(v,true)).collect();
            carry.settled_resources.push((name.into(),args,bits&16,Value(j as u64+1,bits&32==0)));
            key.push(bits as u8);
        }
        let args=[Value(0,true),Value(0x7ff8000000000031,true)];
        LOG.set([0;4]);
        let result=match_carried_resource(&carry,&p,id,&args[..count]);
        let [read,eq,types,values]=LOG.get();
        super::record_bytes(&format!("resource_step_{}",i/256),247,&key,&[],
            &[id as u64,count as u64],0,&[result.map_or(0,|v|v.0),read,eq,types,values]);
    }
}
