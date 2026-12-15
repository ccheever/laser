use exact_plan_analysis as a;
use exact_plan::Value;
use std::io::Write;
struct Cases(std::fs::File);
impl Cases {
    fn new(name:&str)->Self { Self(std::fs::File::create(format!("{name}.bin")).unwrap()) }
    fn case(&mut self, op:u32, input:impl AsRef<[u8]>, expected:impl AsRef<[u8]>) {
        let (s,d)=(input.as_ref(),expected.as_ref());
        for v in [op,s.len() as u32,d.len() as u32] {self.0.write_all(&v.to_le_bytes()).unwrap()}
        self.0.write_all(s).unwrap();
        self.0.write_all(d).unwrap();
    }
}
fn value(x:Option<Value>)->Vec<u8>{ x.map(|v|v.to_bytes()).unwrap_or_default() }
fn random()->impl Iterator<Item=u32>{
    let mut x=0x5eed1234u32;
    (0..64).map(move |_|{ x=x.wrapping_mul(1664525).wrapping_add(1013904223); x })
}
fn page(){
    use a::page::*;
    let mut f=Cases::new("page");
    for b in (0..2048).chain([1<<16,3<<16|1024,1<<13,!0xC000,!0x8000,!0,16385,49152,2<<16,2048,5120,6144,5120|5<<16,32768]).chain(random()){
        let p=Page::from_bits(b);
        let wire=[p.hidden as u8,p.background.map_or(2,u8::from),p.on_line as u8,p.can_share as u8,p.can_share_files as u8,p.can_share_pictures as u8,p.can_open_files as u8,p.iframe_partition as u8,p.has_focus as u8,p.navigation,p.frozen as u8,p.persisted as u8,p.restores as u8,p.gpu_tier,(p.restores>>8)as u8];
        f.case(0,b.to_le_bytes(),wire);
        f.case(1,wire,p.bits().to_le_bytes());
        f.case(2,b.to_le_bytes(),[p.in_background() as u8]);
        if [0,15,16,128,1024,8192,2048,5120,6144,131072,u32::MAX,64].contains(&b){
            for k in FIELDS.iter().copied().chain(["?"]){
                f.case(3,[&b.to_le_bytes()[..],k.as_bytes()].concat(),value(p.field(k)));
            }
            f.case(4,b.to_le_bytes(),Value::str(p.gpu_tier()).to_bytes());
        }
    }
}
fn main(){page();}
