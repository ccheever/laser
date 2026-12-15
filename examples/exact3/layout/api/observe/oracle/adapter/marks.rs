use super::obs_wire::{key,row};
use observe_k as k;

#[derive(Default)]
struct Index(Vec<u64>);
impl Index {
    fn len(&self)->usize {self.0.get(3).copied().unwrap_or(0) as usize}
    fn put(&mut self,key:u64,value:u64)->bool {
        let need=(self.len()+1)*8;
        if self.0.len()<need {self.0.resize(need,0);}
        match k::la_obs_put(&mut self.0,key,value).unwrap() {
            1=>true,2=>false,_=>unreachable!("reserved two radix nodes"),
        }
    }
    fn slot(&self,key:u64)->Option<usize> {
        k::la_obs_find(&self.0,key).unwrap().checked_sub(1).map(|n|n as usize)
    }
}

#[derive(Default)]
pub(crate) struct Overlays {
    index:Index,
    cold:std::cell::OnceCell<BTreeSet<usize>>,
}
// Only ColdContext's borrowed public API requires this concrete Rust type.
// The active set, placements, and retirement do not read the projection.
impl std::ops::Deref for Overlays {
    type Target=BTreeSet<usize>;
    fn deref(&self)->&Self::Target {
        self.cold.get_or_init(|| {
            let mut keys=vec![0;self.index.len()];
            assert!(k::la_obs_overlay_view(&self.index.0,&mut keys).unwrap());
            keys.into_iter().map(|key|usize::try_from(key).unwrap()).collect()
        })
    }
}
impl Overlays {
    fn retirement(self)->impl Iterator<Item=()> {
        // FragmentArena uses the upper size hint for immediate disposal.
        let n=self.index.len();
        let mut cursor=[0,u32::try_from(n).unwrap()];
        std::iter::from_fn(move || {
            let _=&self;
            match k::la_bookmarks_clear(&mut cursor,&[]).unwrap() {
                2=>Some(()), 0=>None, _=>unreachable!(),
            }
        }).take(n)
    }
}

#[derive(Default)]
pub(crate) struct Bookmarks {
    index:Index,
    values:Vec<(u64,Bookmark)>,
}
struct Saved {children:ChildList, cursor:[u64;9]}
impl Bookmark {
    pub fn new(fragment:FragmentId,serial:u64)->Self {
        Self{fragment,serial,first:usize::MAX,end:0,overlays:Overlays::default()}
    }
    pub fn changed(&mut self,first:usize,end:usize) {
        let mut r=[self.first as u64,self.end as u64];
        assert!(k::la_obs_range(&mut r,first as u64,end as u64).unwrap());
        self.first=usize::try_from(r[0]).unwrap();
        self.end=usize::try_from(r[1]).unwrap();
    }
    pub fn dirty_range(&self)->(usize,usize) {(self.first,self.end)}
}
impl Bookmarks {
    pub fn get(&self,node:&NodeKey)->Option<&Bookmark> {
        Some(&self.values[self.index.slot(key(*node))?].1)
    }
    pub fn get_mut(&mut self,node:&NodeKey)->Option<&mut Bookmark> {
        Some(&mut self.values[self.index.slot(key(*node))?].1)
    }
    pub(crate) fn keep(&mut self,arena:&FragmentArena,node:NodeKey,fragment:FragmentId,serial:u64) {
        let mark=Bookmark::new(fragment,serial);
        if let Some(old)=self.get_mut(&node) {
            arena.retire_values(std::mem::replace(old,mark).overlays.retirement());
        } else {
            assert!(self.index.put(key(node),self.values.len() as u64+1));
            self.values.push((key(node),mark));
        }
    }
    pub fn overlay(&mut self,node:&NodeKey,child:usize) {
        if let Some(m)=self.get_mut(node) {
            if m.overlays.index.put(child as u64,1) {m.overlays.cold.take();}
        }
    }
    pub fn remove(&mut self,arena:&FragmentArena,node:&NodeKey) {
        let p=k::la_obs_erase(&mut self.index.0,key(*node)).unwrap();
        if p!=0 {
            let at=(p-1) as usize;
            let old=self.values.swap_remove(at).1;
            if at<self.values.len() {assert!(!self.index.put(self.values[at].0,p));}
            arena.retire_values(old.overlays.retirement());
        }
    }
    pub fn clear(&mut self,arena:&FragmentArena) {
        if self.is_empty() {return;}
        let mut table=std::mem::take(self);
        let mut cursor=[0;2];
        let mut held=None;
        arena.retire_steps(std::iter::from_fn(move || {
            let count=table.values.last().map(|(_,m)|u32::try_from(m.overlays.index.len()).unwrap());
            cursor[0]=0;
            match k::la_bookmarks_clear(&mut cursor,count.as_slice()).unwrap() {
                1=>{held=table.values.pop();Some(())}
                2=>Some(()),
                _=>{held.take();None},
            }
        }));
    }
    pub fn is_empty(&self)->bool { k::la_bookmarks_is_empty(u32::try_from(self.index.len()).unwrap()).unwrap() }
}
