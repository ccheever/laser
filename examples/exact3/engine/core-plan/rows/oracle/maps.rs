extern crate alloc;
extern crate exact_core_plan;
mod state {
    #[path = "index.rs"]
    mod index;
    #[path = "readers.rs"]
    mod readers;
    use index::PositionMap;
    use readers::Readers;
    pub fn exercise() {
        let (lists,walk)=include!("walk.rs");
        let mut positions=PositionMap::default();
        let mut readers=Readers::default();
        let mut seed=0x5b38139cu32;
        let mut vectors:Vec<(usize,&str,Option<usize>)>=vec![(0,"",Some(0)),(0,"",Some(u32::MAX as usize)),(0,"",Some(u32::MAX as usize)),
            (0,"aa",Some(8)),(0,"a",Some(1)),(0,"a\0",Some(9)),(0,"a",None),
            (0,"é",Some(3)),(0,"aa",None),(0,"a\0",None),(0,"é",None),(0,"",None),
            (u32::MAX as usize,"𐀀",Some(9)),(1,"a",Some(12)),(1,"a",None),(1,"a",None)];
        for i in walk {
            for id in lists[i] {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let value=(seed&3!=0).then_some(seed>>8);
                vectors.push((((seed>>5)%4) as usize,*id,value.map(|n|n as usize)));
            }
        }
        let edge=1usize<<32;
        for v in [edge-1,edge,edge+3] {
            vectors.push((v,"k",Some(v)));
            vectors.push((v,"m",Some(v)));
        }
        let mut saved=None;
        for (i,(cell,id,value)) in vectors.into_iter().enumerate(){
            if i%10==0 { saved=Some((positions.clone(),readers.clone())); }
            if i%10==9 { (positions,readers)=saved.take().unwrap(); }
            let c=cell as usize;
            if let Some(pos)=value { positions.insert(id,pos as usize); readers.add(c,id); }
            else {positions.remove(id);readers.change(c,id,false);}
            let pos=positions.get(id).map_or(0,|v|*v as u64+1);
            if pos!=0 { assert_eq!(positions[id],positions[&id.to_string()]); }
            let cells:Vec<_>=readers.cells().collect();
            let ids:Vec<_>=readers.ids(c).collect();
            assert_eq!(readers.contains(c),!ids.is_empty());
            assert_eq!(readers.count(c),ids.len());
            println!("{cell}\t{:?}\t{}\t{pos}\t{}\t{cells:?}\t{:?}",
                 id.as_bytes(),value.map_or(0,|v| v as u64+1),positions.len(),ids.iter().map(|s|s.as_bytes()).collect::<Vec<_>>());
        }
    }
}
fn main(){state::exercise();}
