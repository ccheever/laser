type Checked<T>=Result<T,String>;
struct Plan {mutations:Vec<()>,resources:Vec<u8>}
fn platform(_: &Plan,r:&u8)->bool{r&1!=0}
mod world {pub(super) fn resource(_: &super::Plan,r:&u8)->bool{r&2!=0}}
mod app_data {pub(super) mod esm {pub(crate) fn resource(_: &crate::Plan,r:&u8)->bool{r&4!=0}}}
include!("mount-reference.rs");
#[cfg(linked)]
mod k {include!(env!("BINDINGS"));}
fn hex(s:&str)->String{
    use std::fmt::Write;
    let mut result=String::new();
    for b in s.bytes(){write!(&mut result,"{b:02x}").unwrap();}
    result
}
fn vector(source:&str,plan:&Plan){
    let (tag,answer)=match request_mount(source,plan){Ok(v)=>("Ok",v),Err(e)=>("Err",e)};
    println!("{}\t{:?}\t{}\t{tag}\t{}",plan.mutations.len(),plan.resources,hex(source),hex(&answer));
}
fn main(){
    let plan=Plan{mutations:vec![],resources:vec![]};
    if std::env::args().len()==1{
        include!("mount-seeds.rs");
        for flags in [vec![],vec![0],vec![1,2,4],vec![7,0]] {
            for mutations in [vec![],vec![()]] {
                vector("a/*resource.mount*/é",&Plan{resources:flags.clone(),mutations});
            }
        }
        return;
    }
    #[cfg(linked)] {
        let mut dst=[0;1024];
        let mut cases=0;
        let mut random=0x4f432ddeu32;
        for i in 0..1_000_000 {
            random=random.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut source=String::new();
            for part in 0..(random%9) {
                source.push_str(["/*resource.mount*/","x","a\n","𝄞","\0","/*resource.mount*","/","/*"][((random>>(part*3))%8) as usize]);
            }
            let rows=if i%3==0{vec![]}else{vec![random as u8&7,((random>>3) as u8)&7]};
            let p=Plan{mutations:vec![();i%2],resources:rows};
            let want=request_mount(&source,&p);
            let n=k::web_mutation_mount(source.as_bytes(),p.mutations.len() as u32,&p.resources,&mut dst).unwrap();
            let got=if n>=0{Ok(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned())}
                else{let m=k::web_mutation_error(n,&mut dst).unwrap();Err(std::str::from_utf8(&dst[..m as usize]).unwrap().to_owned())};
            assert_eq!(got,want,"case {i} {source:?}");
            cases+=1;
        }
        println!("{cases}");
    }
}
mod resource {pub(crate) use super::request_mount;}
