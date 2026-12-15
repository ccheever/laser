// The web caller supplies these immutable plan facts. Execute the original
// guard function and anchor checker with injected recovery and slot facts.
struct Plan {
    resources: Vec<Row>,
    slots: Vec<u32>,
    recover: bool,
}
struct Row { gate: Vec<u8> }
type Checked<T> = Result<T,String>;
mod resource {
    pub(super) fn slots(p:&super::Plan)->&[u32] { &p.slots }
}
mod active { pub mod events { include!("events.rs"); } }
fn infallible_status_recovery(p:&Plan)->bool {p.recover}
include!("turn_body.rs");

fn vector(kind:&str,tag:u64,input:&str,answer:Checked<String>){
    fn hex(bytes:&[u8])->String{bytes.iter().map(|c|format!("{c:02x}")).collect()}
    let mut data=(input.len() as u32).to_le_bytes().to_vec();
    data.extend_from_slice(input.as_bytes());
    let (status,text)=match answer {Ok(s)=>(0,s),Err(e)=>(1,e)};
    println!("{kind}\t{tag}\t{}\t{status}\t{}",hex(&data),hex(text.as_bytes()));
}

include!("select.rs");
fn main(){
    let text=select_template(include_str!("resource.js"),"reask",true);
    let runtime=text.as_str();
    for (resources,gated,reads) in [(0,false,false),(1,false,false),(1,false,true),(1,true,false),(2,false,false)]{
        let mut p=Plan{resources:(0..resources).map(|_|Row{gate:vec![1;gated as usize]}).collect(),
            slots:vec![],recover:resources==1 && !gated && !reads};
        for n in [0,1,12] {
            p.slots=vec![0;n];
            for finite in [false,true] {
                let mut s=String::new();
                let verdict=guard_resource_turn(&p,&mut s,runtime.into(),finite);
                if n==0 && !finite {
                    vector("runtime",resources+4*gated as u64+8*reads as u64,runtime,verdict);
                }
                if resources==1 && !reads {
                    vector("turn",n as u64+256*finite as u64+512*gated as u64,"",Ok(s));
                }
            }
        }
        if resources==0 {
            for anchor in ["entry.status='Consumed';resource.pending=false;",
                "if(!kind)resource.value=value;gates();render();return 'Accepted';",
                "if(resource.enabled)ask(index,before[index]===false);else cancel(resource);",
                "gates();render();"] {
                for replace in [String::new(),anchor.repeat(2)] {
                    let Some(pos)=runtime.rfind(anchor) else {panic!("missing fixture anchor")};
                    let mut source=runtime.to_owned();
                    source.replace_range(pos..pos+anchor.len(),&replace);
                    vector("runtime",0,&source,guard_resource_turn(&p,&mut String::new(),source.clone(),false));
                }
            }
        }
    }
}
