#![allow(dead_code, unused_variables, unused_imports)]
// Test-only adapter. Bind one successful call to each export, using
// the representation of the corresponding Rust observation. Exercise
// the same result-use check with and without the stock substitution.
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k { include!(concat!(env!("OUT_DIR"), "/witness.rs")); }
use exact_gpu_device::Filter;
mod frame {
    pub struct Batch {pub geometry:u32,pub scope:Option<u32>}
    impl Batch {pub fn emits(&self)->bool{true}}
    pub struct Plan{pub producer:usize,pub batches:Vec<Batch>}
}
mod stock {
    use super::{frame::{Plan,Batch},k};
    use exact_game_core::{ViewId,data::{KeyMap,KeySet,PackKey}};
    #[derive(Default)]
    pub(crate) struct RenderCounters {
        geometry_user_visits:u64, geometry_user_set_ops:u64, geometry_user_sets:[u64;2],
    }
    include!(concat!(env!("OUT_DIR"), "/world.rs"));
    pub fn view()->(u32,u32,bool,u64){
        let mut v=WorldViews{tracking:true,..Default::default()};
        let id=ViewKey(ViewId(9));
        v.update(id,&[vec![Plan{producer:0,batches:vec![Batch{geometry:1,scope:None}]}]],
                 [false,false],&mut RenderCounters::default());
        let mut scopes=KeySet::new();
        v.wake(0,1,&mut scopes);
        let answer=scopes.iter().next().unwrap().0.unwrap().0;
        let recorded=v.drawn(id);
        (recorded.unwrap().len() as u32,if v.tracking(){2}else{1},recorded.is_some(),answer as u64)
    }
}
fn main(){
    let selected=std::env::args().nth(1).unwrap_or_default();
    let stock=std::env::args().nth(2).as_deref()==Some("stock");
    macro_rules! compare {
        ($entry:ident, ($($arg:expr),*), $oracle:expr) => {{
            let expected=$oracle;
            let result=k::$entry($($arg),*).unwrap();
            let name=stringify!($entry);
            let observed=if stock && selected==name {expected} else {result};
            if selected==name {
                // The successful K result was changed in the binding.
                // Returning the original Rust answer hides this change.
                assert_ne!(observed,expected,"masked K result {}",name);
            } else {
                assert_eq!(observed,expected,"Rust differential {}",name);
            }
            println!("{}",name);
        }}
    }
    let attr=VertexFormat::Float32;
    let mut g=Geometry::new("p",&[attr],vec![0;16],Some(vec![1,2]));
    let stride=g.vertices.stride() as u64;
    let count=g.vertices.len();
    let m=g.indices.as_ref().unwrap();
    let width=m.stride() as u32;
    compare!(rc_attribute,(attr as u32),bytes_of(attr));
    compare!(rc_vertex_count,(stride,16),count as u64);
    let bytes=m.bytes(0,2).to_vec();
    let size=m.byte_len();
    let (lo,hi)=g.reach(0,2);
    let pair=(lo as u64)<<32|hi as u64;
    compare!(rc_index_plan,(&[1,2],count,2,0,2),(hi as u64)<<32|width as u64);
    compare!(rc_index_size,(2,width),size);
    let mut backing=[0;4];
    compare!(rc_geometry_write,(&[],&[1,2],width,0,&mut backing),bytes.len()==backing.len());
    assert_eq!(backing.as_slice(),bytes);
    compare!(rc_geometry_reach,(&bytes,0,2,width),pair);
    let mut cache=[k::RcAssetsReach::default()];
    compare!(rc_assets_cache,(&mut cache,0,2,0,2,pair,true),g.reaches.borrow().len() as u32-1);
    let headers=[k::rc_registration_new(19,0).unwrap(),k::rc_registration_new(19,1).unwrap()];
    let counts=[2,1];
    let expected:Vec<_>=counts.iter().enumerate().flat_map(|(p,&n)|
        (0..n).map(move |g| (p as u64)<<32 | g as u64)).collect();
    let mut drawn=[0;3];
    compare!(rc_assets_catalog,(&headers,&counts,19,&mut drawn),expected.len() as u64);
    assert_eq!(expected,drawn);
    let names=[vec!["a","b"],vec!["c"]];
    let found=names.iter().enumerate().find_map(|(p,a)|a.iter().position(|n|*n=="c")
        .map(|i|((p as u64)<<32)|i as u64)).unwrap_or(u64::MAX);
    compare!(rc_assets_route,(&headers,&counts,&[0,0,1],2,19),found);
    let mut table=k::RcReachTable::default();
    let id=table.id;
    let mut tree=k::rc_index_new().unwrap();
    let mut inline=[k::RcReach::default();4];
    let geom=k::RcGeometry{elements:g.elements,..Default::default()};
    compare!(rc_assets_fill,(&mut table,&mut inline,&mut tree,&mut [],&geom,id,0,2,pair,false),g.reaches.borrow().len()==1);
    compare!(rc_assets_lookup,(&table,&inline,&mut tree,&mut [],&geom,id,0,2),u32::from(g.reaches.borrow().len()==0));
    assert_eq!(tree.old,pair);
    let n=g.write_indices(0,&[3]);
    compare!(rc_index_dirty,(0,1,width),n/width as u64);
    compare!(rc_assets_invalidate,(1,width),g.reaches.borrow().len() as u32);
    g.remember(0,0,1);
    compare!(rc_assets_arrival,(false,0,0,1),u64::from(g.arrival.is_some()));
    let (n,phase,recorded,scope)=stock::view();
    let mut world=k::RcAssetsWorld{tracking:1,..Default::default()};
    let mut seats=[k::RcAssetsSeat::default()];
    let mut owners=[k::RcAssetsOwner::default()];
    let mut ids=[0];
    let mut draws=[0];
    let mut scratch=[0];
    compare!(rc_assets_draw,(&mut scratch,0,0,1,true,false),n);
    compare!(rc_assets_tracking,(2,true,true,false),phase);
    compare!(rc_assets_world,(&mut world,&mut seats,&mut draws,&mut owners,&mut ids,9,&scratch,false,false,false),recorded);
    compare!(rc_assets_saved,(&seats,1,9),n as u64);
    compare!(rc_assets_scope,(&world,&owners,&ids,0,1,0),scope);
    let mut reg=producer::Reg::default();
    producer::Registrar{registered:&mut reg}.sampler(7,Filter::Nearest);
    let (binding,desc,clamp)=reg.samplers.pop().unwrap();
    let word=(binding as u64)<<32|(clamp as u64)<<16|(desc.min as u64)<<10;
    compare!(rc_sampler,(0,7,0,0,0,1),word);
    let fmt=Format::Rgba8Unorm;
    let f=fmt as u32;
    let bound=8;
    let a=Array{format:fmt,size:[2,1],layers:1,levels:1};
    let host=Host{gpu:Gpu{bound}};
    let raw=LayerWrite{slot:0,array:0,layer:0,mip:0,rect:[0,0,2,1],row:0};
    let w=k::RcLayerWrite{width:2,height:1,..Default::default()};
    let pixels=[1,2,3,4,5,6,7,8];
    let mut actual=[0;8];
    let mut original=[0;8];
    retained(&a,raw.rect,0,&mut original,&pixels);
    compare!(rc_assets_name,(b"pool",b"pool"),"pool"=="pool");
    compare!(rc_assets_minimum,(4,f),fmt.bytes_per_block().max(4));
    compare!(rc_layer_bound,(f,2,bound),fmt.row_bytes(2)<=bound as u64);
    compare!(rc_layer_widest,(f,bound,false),widest(Gpu{bound},&a,false));
    compare!(rc_layer_accept,(&w,f,2,1,1,1,bound,8),host.accepts(&a,raw,&pixels));
    compare!(rc_layers_write,(&w,f,2,0,1,false,false,&pixels,&mut actual),original==pixels);
    assert_eq!(actual,original);
    let plan=step(&a,raw,bound,false);
    let bytes=upload(&a,raw,plan[0],false,0,&original).len() as u32;
    compare!(rc_assets_window,(&w,f,2,0,1,0,false,8,8),k::RcAssetsWindow{
        base:0,cols:a.size[0],span:bytes,offset:0,bytes,rows:plan[0],next:plan[6]});
    let mut rows=[k::RcLayerWrite::default()];
    let mut job=k::RcAssetsUpload{room:bound,..Default::default()};
    let (count,commands,epoch,left)=original_queue::sample();
    compare!(rc_assets_hooks,(false,false),1u32);
    compare!(rc_assets_rebuild,(&mut rows,0,1,0,0,0,2,1,1,2),count as u64);
    compare!(rc_assets_store,(&mut rows,0,&w,0),k::RcAssetsClose{count,epoch});
    compare!(rc_assets_pending,(false,count),count!=0);
    compare!(rc_assets_begin,(&mut job,&w,f,bound,false,false),commands);
    compare!(rc_assets_publish,(&mut job,&mut rows,0),plan[7]!=0);
    compare!(rc_assets_close,(&job,&mut rows,0,false),k::RcAssetsClose{count:left,epoch});
}
