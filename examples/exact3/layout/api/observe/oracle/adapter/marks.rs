use super::obs_wire::{key,row};
use observe_k as k;

struct Saved {children:ChildList, cursor:[u64;9]}

// A borrowed return value. Only K reads or writes the persistent page image.
#[derive(Clone,Copy)]
pub(crate) struct Bookmark<'a> {
    pub fragment:FragmentId,
    pub serial:u64,
    first:usize,
    end:usize,
    pub overlays:&'a Overlays,
}
impl Bookmark<'_> {
    pub fn dirty_range(&self)->(usize,usize) {(self.first,self.end)}
}
pub(crate) struct Dirty<'a>(&'a mut Bookmarks,u64);
impl Dirty<'_> {
    pub fn changed(self,first:usize,end:usize) {
        assert_eq!(self.0.change(2,self.1,first as u64,end as u64).0,1);
    }
}

// Token-indexed backing loans. Token zero lends the immutable empty view.
#[derive(Default)]
pub(crate) struct Overlays {
    index:Vec<u64>,
    cold:std::cell::OnceCell<Vec<usize>>,
}
impl std::ops::Deref for Overlays {
    type Target=[usize];
    fn deref(&self)->&Self::Target {
        self.cold.get_or_init(|| {
            let mut view=vec![0u64;self.len_keys()];
            assert!(k::la_saved_view(&self.index,&mut view).unwrap());
            view.into_iter().map(|n|usize::try_from(n).unwrap()).collect()
        })
    }
}
impl Overlays {
    fn len_keys(&self)->usize {self.index.get(3).copied().unwrap_or(0) as usize}
    fn retirement(self)->impl Iterator<Item=()> {
        // Preserve the arena's upper size hint for immediate disposal.
        let n=self.len_keys();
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
    directory:Vec<u64>,
    image:Vec<u64>,
    loans:Vec<Overlays>,
}
impl Bookmarks {
    fn change(&mut self,op:u32,node:u64,a:u64,b:u64)->(u32,usize) {
        let mut reply=[0;5];
        loop {
            let code=k::la_obs_saved_change(&mut self.directory,&mut self.image,op,node,a,b,&mut reply).unwrap();
            match code {
                0..=2=>return (code,reply[4] as usize),
                3=>{
                    let n=self.loans.len().max(4)*2;
                    self.directory.resize(n*8,0);
                    self.image.resize(2+n*7,0);
                    self.loans.resize_with(n+1,Default::default);
                }
                _=>unreachable!("invalid bookmark loan"),
            }
        }
    }
    pub fn get(&self,node:&NodeKey)->Option<Bookmark<'_>> {
        let mut r=[0;5];
        k::la_obs_saved_read(&self.directory,&self.image,key(*node),&mut r).unwrap().then(||Bookmark{
            fragment:FragmentId(r[0] as u32),serial:r[1],first:r[2] as usize,end:r[3] as usize,
            overlays:&self.loans[r[4] as usize],
        })
    }
    pub fn get_mut(&mut self,node:&NodeKey)->Option<Dirty<'_>> {
        self.get(node)?;
        Some(Dirty(self,key(*node)))
    }
    pub(crate) fn keep(&mut self,arena:&FragmentArena,node:NodeKey,fragment:FragmentId,serial:u64) {
        let (code,token)=self.change(1,key(node),fragment.0 as u64,serial);
        if code==2 {arena.retire_values(std::mem::take(&mut self.loans[token]).retirement());}
        else {assert_eq!(code,1);}
    }
    pub fn overlay(&mut self,node:&NodeKey,child:usize) {
        let (code,token)=self.change(4,key(*node),0,0);
        if code==0 {return;}
        let loan=&mut self.loans[token];
        let need=(loan.len_keys()+1)*8;
        if loan.index.len()<need {loan.index.resize(need,0);}
        match k::la_obs_put(&mut loan.index,child as u64,1).unwrap() {
            1=>{loan.cold.take();}, 2=>(), _=>unreachable!("reserved two radix nodes"),
        }
    }
    pub fn remove(&mut self,arena:&FragmentArena,node:&NodeKey) {
        let (code,token)=self.change(3,key(*node),0,0);
        if code==2 {arena.retire_values(std::mem::take(&mut self.loans[token]).retirement());}
    }
    pub fn clear(&mut self,arena:&FragmentArena) {
        if self.is_empty() {return;}
        let mut table=std::mem::take(self);
        let mut cursor=[0;2];
        let mut held=None;
        arena.retire_steps(std::iter::from_fn(move || {
            if cursor[1]==0 {
                let (code,token)=table.change(5,0,0,0);
                if code==0 {held.take();return None;}
                let loan=std::mem::take(&mut table.loans[token]);
                cursor[0]=0;
                assert_eq!(k::la_bookmarks_clear(&mut cursor,&[loan.len_keys() as u32]).unwrap(),1);
                held=Some(loan);
            } else {
                assert_eq!(k::la_bookmarks_clear(&mut cursor,&[]).unwrap(),2);
            }
            Some(())
        }));
    }
    pub fn is_empty(&self)->bool {
        k::la_bookmarks_is_empty(self.directory.get(3).copied().unwrap_or(0) as u32).unwrap()
    }
}
