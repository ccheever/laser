use exact_canvas_vello::replay::{Frame,Host,Replayer};
use vello::{Scene,kurbo::BezPath,peniko::ImageData};
use std::{hint::black_box,time::Instant};
struct NoExternal;
impl Host for NoExternal {
 fn text(&mut self,_:&[f64],_:&[u32],_:bool)->Option<BezPath>{panic!("geometry fixtures have no text")}
 fn image(&mut self,_:&str)->Option<ImageData>{panic!("geometry fixtures have no images")}
}
fn main(){
 let names=["arc","caps","dash","arcto","roundrect","linear","radial","alpha","composite","clip","clear"];
 let lists:Vec<_>=names.iter().map(|n|std::fs::read(format!("census-canvas/{n}.bin")).unwrap()).collect();
 let bytes:usize=lists.iter().map(Vec::len).sum();
 let mut players:Vec<_>=names.iter().map(|_|Replayer::new(300,200,2.0)).collect();
 let mut frames:Vec<_>=names.iter().map(|_|Frame{scene:Scene::new(),keep:false,shadows:vec![]}).collect();
 let start=Instant::now();let mut n=0;
 while start.elapsed().as_secs_f64()<25.0 {
  for ((p,f),list) in players.iter_mut().zip(&mut frames).zip(&lists){
   f.scene.reset(); f.shadows.clear();p.apply(black_box(list),f,&mut NoExternal).unwrap();
   assert!(p.unsupported.is_empty(),"{:?}",p.unsupported);black_box(&f.scene);
  }
  n+=1;
 }
 eprintln!("gallery cells={} bytes={bytes} iterations={n} elapsed={:?}",names.len(),start.elapsed());
}
