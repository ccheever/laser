// The original lazy reader writes the selected descriptor through
// write_pipeline. Record that call without creating a GPU object.
type PendingPipeline=(u64,u64,bool);
struct Gpu{
    lazy:Vec<Vec<Option<PendingPipeline>>>,
    lazy_left:usize,
    lazy_visits:u64,
    scan:bool,
}
struct Pipeline{lazy:bool}
struct Registered{pipelines:Vec<Pipeline>}
struct Slot{registered:Registered}
enum RenderFault{LazyPipelineScan}
type Writer=Vec<u32>;
impl Gpu{
    fn fault(&self,_:RenderFault)->bool{self.scan}
    fn write_pipeline(&self,w:&mut Writer,_:usize,_:usize,_:&Slot,entry:PendingPipeline){
        w.push(entry.0 as u32);
        w.push(entry.1 as u32);
        w.push(entry.2 as u32);
    }
}
include!(concat!(env!("OUT_DIR"),"/lazy_body.rs"));
pub fn trace(mask:u32)->Vec<u32>{
    let count=mask&63;
    let mut gpu=Gpu{lazy:vec![vec![None;3];2],lazy_left:0,lazy_visits:0,scan:mask&64!=0};
    for j in 0..6{
        if count&(1<<j)!=0{
            gpu.lazy[j/3][j%3]=Some((j as u64+11,j as u64+22,j%2==1));
            gpu.lazy_left+=1;
        }
    }
    let slot=Slot{registered:Registered{pipelines:(0..3).map(|_|Pipeline{lazy:true}).collect()}};
    let mut out=vec![mask];
    for j in [4,1,4,3,2,0,5,2]{
        let mut w=Vec::new();
        gpu.ensure_pipeline(&mut w,j/3,(j%3) as u32,&slot);
        w.resize(3,0);
        out.extend(w);
        out.extend([gpu.lazy_left as u32,gpu.lazy_visits as u32]);
    }
    out
}
