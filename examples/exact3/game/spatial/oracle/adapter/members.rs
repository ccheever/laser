// The data declarations and sides forwarding precede this file.
// Runs are borrowed by the caller as &[Item]. All capacity, position,
// move, mask and cost decisions come from the K protocol.
use crate::shape::triple;
use game_k::shape as k;
fn size(n: usize)->u32 { n.try_into().unwrap() }
impl From<k::SpaceCost> for Cost {
    fn from(c:k::SpaceCost)->Self {
        assert_eq!(c.error,0);
        Self{compared:c.compared.into(),moved:c.moved.into(),growth:c.growth,
             allocations:c.allocations.into(),masks:c.masks}
    }
}
impl Item {
    pub fn spread(&self)->bool { k::game_space_spread(self.sides).unwrap() }
    pub fn bits(&self)->[u32;6] {
        let mut bits=[0;6];
        assert!(k::game_space_item_bits(triple(self.min),triple(self.max),&mut bits).unwrap());
        bits
    }
}
impl Members {
    pub fn new(shifting:bool)->Self { Self{shifting,..Self::default()} }
    pub fn len(&self)->usize { self.len as usize }
    pub fn layers(&self)->u32 {
        self.runs.iter().fold(0,|all,r|k::game_space_join_mask(all,r.mask,size(r.items.len())).unwrap())
    }
    fn find(&self,mask:u32)->k::SpaceFindRun {
        let mut f=k::game_space_find_start(size(self.runs.len())).unwrap();
        while f.lo!=f.hi {
            f=k::game_space_find_next(&f,mask,self.runs[f.at as usize].mask).unwrap();
        }
        f
    }
    pub fn add(&mut self,item:Item,mask:u32)->(u32,Cost) {
        let f=self.find(mask);
        let r=f.at as usize;
        let buf=if f.found {Some(&self.runs[r].items)} else {self.spare.last()};
        #[cfg(test)]
        let linear=self.growth.linear;
        #[cfg(not(test))]
        let linear=false;
        let p=k::game_space_reserve_item(&f,size(self.runs.len()),size(self.runs.capacity()),
            size(self.spare.len()),size(self.spare.capacity()),size(buf.map_or(0,Vec::len)),
            size(buf.map_or(0,Vec::capacity)),self.len,linear).unwrap();
        if p.spare>0 {self.spare.reserve_exact(p.spare as usize);}
        if p.directory>0 {self.runs.reserve_exact(p.directory as usize);}
        if !f.found {
            let items=if p.recycle { self.spare.pop().unwrap() } else { Vec::new() };
            self.runs.insert(r,Run{mask,items});
        }
        let v=&mut self.runs[r].items;
        if p.items>0 {v.reserve_exact(p.items as usize);}
        v.push(item);
        self.len=p.total;
        (p.cost.at,p.cost.into())
    }
    pub fn take(&mut self,at:u32,mask:u32,mut moved:impl FnMut(&Item,u32))->Cost {
        let f=self.find(mask);
        let r=f.at as usize;
        let v=&mut self.runs[r].items;
        let p=k::game_space_removal(&f,size(v.len()),at,self.len,self.shifting,self.keep_empty).unwrap();
        let cost=p.cost.into();
        for i in 0..p.cost.moved {
            let pos=p.first+i;
            v[pos as usize]=v[(p.source+i) as usize];
            moved(&v[pos as usize],pos);
        }
        v.pop();
        if p.retire {self.spare.push(self.runs.remove(r).items);}
        self.len=p.total;
        cost
    }
    pub fn reshape(&mut self,at:u32,mask:u32,min:[f32;3],max:[f32;3])->Cost {
        let f=self.find(mask);
        let v=&mut self.runs[f.at as usize].items;
        let n=size(v.len());
        let i=&mut v[at as usize];
        let value=k::SpaceItem{lo:triple(i.min),hi:triple(i.max),id:i.index,sides:i.sides};
        let next=k::game_space_reshape_item(&f,n,at,&value,triple(min),triple(max)).unwrap();
        i.min=[next.lo.x,next.lo.y,next.lo.z];
        i.max=[next.hi.x,next.hi.y,next.hi.z];
        Cost{compared:f.compared.into(),..Default::default()}
    }
    pub fn listed(&self)->Vec<(u32,u32,[u32;6],u8,u32)> {
        let data:Vec<_>=self.runs.iter().flat_map(|r|r.items.iter().enumerate().map(|(i,v)|
            (v.index,r.mask,v.bits(),v.sides,size(i)))).collect();
        let ids:Vec<_>=data.iter().map(|v|v.0).collect();
        let mut order=vec![0;ids.len()];
        assert!(k::game_space_listed(&ids,&mut order).unwrap());
        order.into_iter().map(|i|data[i as usize]).collect()
    }
}

#[cfg(all(test, debug_assertions))]
#[path = "members_tests.rs"]
mod tests;
