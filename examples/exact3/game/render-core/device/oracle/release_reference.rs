// A recording table owns exactly one view. Keep the pinned release
// implementation intact and record each destruction in order.
use exact_gpu_device::{Format,Handle,Texture};
type Acquired=([u32;2],Format,Handle<Texture>);
#[derive(Default)]
struct Table(Option<Vec<Acquired>>);
impl Table {
    fn remove(&mut self,view:u32)->Option<Vec<Acquired>>{assert_eq!(view,9);self.0.take()}
    fn set(&mut self,view:u32,held:Vec<Acquired>){assert_eq!(view,9);self.0=Some(held)}
}
struct Msaa{acquired:Table}
type Writer=Vec<u32>;
fn let_go(_: &mut Msaa,w:&mut Writer,size:[u32;2],texture:Handle<Texture>){
    assert_eq!(size,[texture.index%3,45]);
    w.push(texture.index)
}
include!(concat!(env!("OUT_DIR"),"/release_body.rs"));
pub fn trace(mask:u32)->Vec<u32>{
    let n=(mask>>4)%8;
    let held=(0..n).map(|i|([i%3,45],
        if i%2==1{Format::Depth32Float}else{Format::Rgba8Unorm},Handle::new(i,1))).collect();
    let mut msaa=Msaa{acquired:Table(Some(held))};
    let mut w=Vec::new();
    release(&mut msaa,&mut w,9,(mask&3!=3).then_some([mask&3,45]),[mask&4!=0,mask&8!=0]);
    let mut out=vec![mask,w.len() as u32];
    out.extend(w);
    let kept=msaa.acquired.0.unwrap_or_default();
    out.push(kept.len() as u32);
    out.extend(kept.iter().map(|e|e.2.index));
    out
}
