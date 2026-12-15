// No allocation of scene tables is needed to observe the callback grant.
// Compile the original two methods with a collector that records its call.
extern crate self as exact_core_plan;
extern crate self as exact_scene;
extern crate self as exact_core;
const WINDOWS:u32=1;
struct Tables;
mod scene_names { pub struct PublishedRows; pub struct NodeNumbers; }
type Collector=fn(&Tables,Option<&scene_names::PublishedRows>,&scene_names::NodeNumbers,&[u32],&Revision)->bool;
#[derive(Copy,Clone)]
struct RowPairConfig {collect:Collector}
struct View {row_pairs:Option<RowPairConfig>}
struct CoreEngine<const SELECT:u32> {view:View}
struct Header {whole:u32}
struct Revision {header:Header,removals:Vec<u32>,replaces:bool}
include!(concat!(env!("TMPDIR"),"/pair_methods.rs"));

fn probe<const SELECT:u32>(bits:u32){
    let mut e=CoreEngine::<SELECT>{view:View{row_pairs:None}};
    let config=RowPairConfig{collect:|_,_,_,_,_|true};
    e.set_row_pairs((bits&1!=0).then_some(config));
    let whole=bits>>1&1;
    let mut r=Revision{header:Header{whole},removals:vec![2;(bits>>2&1) as usize],replaces:false};
    let parents=vec![1;(bits>>3&1) as usize];
    e.attach_row_pairs(&Tables,None,&scene_names::NodeNumbers,&parents,&mut r);
    println!("{SELECT} {} {whole} {} {} {} {}",bits&1,r.removals.len(),parents.len(),
        u32::from(e.view.row_pairs.is_some()),u32::from(r.replaces));
}
fn main() {
    for bits in 0..16 {
        probe::<0>(bits);
        probe::<1>(bits);
    }
}
