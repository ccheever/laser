use super::obs_wire::{key,row};
use observe_k as k;

#[derive(Default)]
pub(crate) struct Bookmarks {
    keys:Vec<u64>,
    values:Vec<Bookmark>,
}
struct Saved {children:ChildList, cursor:[u32;8]}
fn wide(n:u32)->usize {if n==u32::MAX {usize::MAX} else {n as usize}}
fn unpack(range:u64)->(usize,usize) {(wide((range>>32) as u32),wide(range as u32))}
impl Bookmark {
    pub fn new(fragment:FragmentId,serial:u64)->Self {
        let (first,end)=unpack(k::la_obs_initial_range(0,0,fragment.0,serial).unwrap());
        Self{fragment,serial,first,end,overlays:BTreeSet::new(),ordered:Vec::new()}
    }
    pub fn changed(&mut self,first:usize,end:usize) {
        (self.first,self.end)=unpack(k::la_bookmark_changed(self.first as u32,self.end as u32,first as u32,end as u32).unwrap());
    }
    pub fn dirty_range(&self)->(usize,usize) {unpack(k::la_obs_dirty_range(self.first as u32,self.end as u32).unwrap())}
}
impl Bookmarks {
    pub fn get(&self,node:&NodeKey)->Option<&Bookmark> {
        self.values.get(k::la_bookmarks_get(&self.keys,key(*node)).unwrap() as usize)
    }
    pub fn get_mut(&mut self,node:&NodeKey)->Option<&mut Bookmark> {
        self.values.get_mut(k::la_bookmarks_get(&self.keys,key(*node)).unwrap() as usize)
    }
    pub(crate) fn keep(&mut self,arena:&FragmentArena,node:NodeKey,fragment:FragmentId,serial:u64) {
        let mark=Bookmark::new(fragment,serial);
        let len=self.keys.len();
        self.keys.push(0);
        let p=k::la_bookmarks_keep(&mut self.keys,len as u32,key(node)).unwrap() as usize;
        if p==len {self.values.push(mark);}
        else {
            self.keys.pop();
            arena.retire_values(std::mem::replace(&mut self.values[p],mark).overlays);
        }
    }
    pub fn overlay(&mut self,node:&NodeKey,child:usize) {
        if let Some(m)=self.get_mut(node) {
            let n=m.ordered.len();
            m.ordered.push(0);
            let len=k::la_bookmarks_overlay(&mut m.ordered,n as u32,child as u32).unwrap() as usize;
            m.ordered.truncate(len);
            // ColdContext exposes a borrowed BTreeSet. Keep that Rust ABI projection.
            if len!=n {m.overlays.insert(child);}
        }
    }
    pub fn remove(&mut self,arena:&FragmentArena,node:&NodeKey) {
        let p=k::la_bookmarks_remove(&mut self.keys,key(*node)).unwrap();
        if p!=u32::MAX {
            self.keys.pop();
            arena.retire_values(self.values.swap_remove(p as usize).overlays);
        }
    }
    pub fn clear(&mut self,arena:&FragmentArena) {
        if self.is_empty() {return;}
        let mut table=std::mem::take(self);
        let mut cursor=[0;2];
        let mut overlays=BTreeSet::new().into_iter();
        arena.retire_steps(std::iter::from_fn(move || {
            let count=table.values.last().map(|m|m.ordered.len() as u32);
            cursor[0]=0;
            match k::la_bookmarks_clear(&mut cursor,count.as_slice()).unwrap() {
                1=>{overlays=table.values.pop().unwrap().overlays.into_iter();Some(())}
                2=>overlays.next().map(drop),
                _=>None,
            }
        }));
    }
    pub fn is_empty(&self)->bool { k::la_bookmarks_is_empty(self.keys.len() as u32).unwrap() }
}
