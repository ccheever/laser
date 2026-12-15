extern crate alloc;
use exact_scene::{Node,Item,Kind,Tables,Producer};
use std::collections::BTreeMap;
use std::io::Write;
include!(concat!(env!("TMPDIR"),"/grid_cases.rs"));

mod probe {
    use exact_scene::Snapshot;
    type IdMap<K,V> = std::collections::BTreeMap<K,V>;
    pub mod grid {
        include!(concat!(env!("TMPDIR"),"/grid_private.rs"));
        impl PixelGrid {
            pub fn contains(&self,id:&u32)->bool {self.origins.contains_key(id)}
        }
    }
}

#[derive(Default)]
struct Snapshot {
    roots:Vec<u32>,
    parents:BTreeMap<u32,u32>,
    items:BTreeMap<u32,Item>,
}
impl Snapshot {
    fn put_item(&mut self,item:Item){self.items.insert(item.node.node,item);}
    fn item(&self,id:u32)->Option<&Item>{self.items.get(&id)}
    fn parent(&self,id:u32)->Option<u32>{self.parents.get(&id).copied()}
    fn stock(&self)->exact_scene::Snapshot {
        let mut t=Tables{roots:self.roots.clone(),..Default::default()};
        let mut ids=self.roots.clone();
        ids.reverse();
        while let Some(id)=ids.pop(){
            let item=&self.items[&id];
            ids.extend(item.children.iter().rev());
            t.items.push(item.clone());
        }
        let mut s=exact_scene::Snapshot::default();
        s.apply(&Producer::new(1,1).unwrap().next(t).unwrap().unwrap()).unwrap();
        s
    }
    fn window_frame(&self,id:u32)->Option<(f32,f32,f32,f32)>{self.stock().window_frame(id)}
}

fn record(words:impl IntoIterator<Item=u64>){
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open("placements.bin").unwrap();
    for x in words {f.write_all(&x.to_le_bytes()).unwrap()}
}
fn list(v:&[u32]){record([v.len() as u64]);record(v.iter().map(|&x|x as u64))}
#[derive(Default)]
struct PixelGrid(exact_scene::PixelGrid,probe::grid::PixelGrid);
impl PixelGrid {
    fn contains_key(&self,id:&u32)->bool{
        let present=self.1.contains(id);
        record([2,*id as u64,present as u64]);
        present
    }
    fn update(&mut self,s:&Snapshot,whole:bool,scale:f64,dirty:&[u32],removed:impl IntoIterator<Item=u32>)->&[u32]{
        let removed:Vec<_>=removed.into_iter().collect();
        let stock=s.stock();
        let changed=self.0.update(&stock,whole,scale,dirty,removed.iter().copied());
        assert_eq!(changed,self.1.update(&stock,whole,scale,dirty,removed.iter().copied()));
        let mut forest=vec![s.roots.len() as u32];
        forest.extend(&s.roots);
        record([0,whole as u64,scale.to_bits(),s.items.len() as u64]);
        for (&id,item) in &s.items {
            record([id as u64,(item.node.x as f64).to_bits(),(item.node.y as f64).to_bits()]);
            forest.push(item.children.len() as u32);
            forest.extend(&item.children);
        }
        for v in [&forest[..],dirty,&removed,changed] {list(v)}
        changed
    }
    fn frame(&self,parent:Option<u32>,rect:[f64;4])->[f64;4]{
        let got=self.0.frame(parent,rect);
        record([1,parent.is_some() as u64,parent.unwrap_or(0) as u64]);
        record(rect.into_iter().chain(got).map(f64::to_bits));
        got
    }
}
fn main(){
    std::fs::write("placements.bin",[]).unwrap();
    fixtures();
    record([3]);
    let mut g=PixelGrid::default();
    let mut s=Snapshot{roots:vec![91],..Default::default()};
    s.put_item(node_item(91,1,0.125,0,vec![u32::MAX]));
    s.put_item(node_item(u32::MAX,1,0.25,0,vec![]));
    s.parents.insert(u32::MAX,91);
    for scale in [1.5,1.5,f64::NAN,f64::INFINITY,0.] {
        s.items.get_mut(&91).unwrap().node.x+=0.125;
        g.update(&s,false,scale,&[91,91,u32::MAX],[]);
        g.frame(Some(u32::MAX),[-0.5,-0.5,10.,10.]);
    }
}
