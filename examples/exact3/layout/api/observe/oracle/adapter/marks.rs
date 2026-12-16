use super::obs_wire::{key,row};
use observe_k as k;
use alloc::collections::BTreeSet;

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
pub(crate) struct Dirty<'a>(&'a mut Bank,u64);
impl Dirty<'_> {
    pub fn changed(self,first:usize,end:usize) {
        assert_eq!(self.0.change(2,self.1,first as u64,end as u64).0,1);
    }
}

// A loan can hold this many complete branch/leaf pairs. Extra pages
// are separate ABI calls, even when their total exceeds u32::MAX.
const PER_LOAN:usize=u32::MAX as usize/8;
fn count(index:&[u64])->usize {index.get(3).copied().unwrap_or(0) as usize}

#[derive(Default)]
pub(crate) struct Overlays {
    pages:Vec<Vec<u64>>,
    cold:std::cell::OnceCell<BTreeSet<usize>>,
}
impl std::ops::Deref for Overlays {
    type Target=BTreeSet<usize>;
    fn deref(&self)->&Self::Target {
        self.cold.get_or_init(|| {
            // ColdContext requires a borrowed set. Validate K's ordering
            // before conversion so collection cannot hide a bad answer.
            let mut set=BTreeSet::new();
            let mut append=|n:u64| {
                let child=usize::try_from(n).unwrap();
                assert!(set.last().is_none_or(|&last|last<child));
                set.insert(child);
            };
            if self.pages.len()<=1 {
                let mut view=vec![0u64;self.len_keys()];
                assert!(k::la_saved_view(self.single(),&mut view).unwrap());
                view.into_iter().for_each(append);
            } else {
                let mut first=0;
                for _ in 0..self.len_keys() {
                    let mut view=[0];
                    assert!(k::la_saved_view(&self.window(first,first),&mut view).unwrap());
                    append(view[0]);
                    first=view[0].wrapping_add(1);
                }
            }
            set
        })
    }
}
impl Overlays {
    fn single(&self)->&[u64] {self.pages.first().map_or(&[],Vec::as_slice)}
    fn len_keys(&self)->usize {self.pages.iter().map(|p|count(p)).sum()}
    fn window(&self,first:u64,second:u64)->[u64;16] {
        let mut best=[0;16];
        for page in &self.pages {assert!(k::la_obs_window(&mut best,page,first,second).unwrap());}
        best
    }
    fn poll(&self,c:&mut [u64;9])->u32 {
        let window;
        let index=if self.pages.len()<=1 {self.single()} else {
            window=self.window(c[5],c[3]);
            &window
        };
        k::la_obs_poll(c,index).unwrap()
    }
    fn insert(&mut self,child:u64,limit:usize) {
        for page in &self.pages {
            if count(page)<limit {break;}
            if k::la_obs_find(page,child).unwrap()!=0 {return;}
        }
        if self.pages.last().is_none_or(|p|count(p)==limit) {self.pages.push(Vec::new());}
        let page=self.pages.last_mut().unwrap();
        let need=(count(page)+1)*8;
        if page.len()<need {page.resize(need,0);}
        match k::la_obs_put(page,child,1).unwrap() {
            1=>{self.cold.take();}, 2=>(), _=>unreachable!("reserved two radix nodes"),
        }
    }
    fn retirement(self)->impl Iterator<Item=()> {
        let n=self.len_keys();
        // Keep the exact aggregate size hint. No single page count narrows.
        self.pages.into_iter().flat_map(|page| {
            let mut cursor=[0,u32::try_from(count(&page)).unwrap()];
            std::iter::from_fn(move || {
                let _=&page;
                match k::la_bookmarks_clear(&mut cursor,&[]).unwrap() {
                    2=>Some(()), 0=>None, _=>unreachable!(),
                }
            })
        }).take(n)
    }
}

#[derive(Default)]
pub(crate) struct Bookmarks(Vec<Bank>);
#[derive(Default)]
struct Bank {
    directory:Vec<u64>,
    image:Vec<u64>,
    loans:Vec<Overlays>,
}
impl Bank {
    fn change(&mut self,op:u32,node:u64,a:u64,b:u64)->(u32,usize) {
        let mut reply=[0;5];
        loop {
            let code=k::la_obs_saved_change(&mut self.directory,&mut self.image,op,node,a,b,&mut reply).unwrap();
            match code {
                0..=2=>return (code,reply[4] as usize),
                3=>{
                    let n=(self.loans.len().max(4)*2).min(PER_LOAN);
                    assert!(n>self.directory.len()/8);
                    self.directory.resize(n*8,0);
                    self.image.resize(2+n*7,0);
                    self.loans.resize_with(n+1,Default::default);
                }
                _=>unreachable!("invalid bookmark loan"),
            }
        }
    }
    fn get(&self,node:&NodeKey)->Option<Bookmark<'_>> {
        let mut r=[0;5];
        k::la_obs_saved_read(&self.directory,&self.image,key(*node),&mut r).unwrap().then(||Bookmark{
            fragment:FragmentId(r[0] as u32),serial:r[1],first:r[2] as usize,end:r[3] as usize,
            overlays:&self.loans[r[4] as usize],
        })
    }
}
impl Bookmarks {
    pub fn get(&self,node:&NodeKey)->Option<Bookmark<'_>> {
        self.0.iter().find_map(|bank|bank.get(node))
    }
    fn bank(&mut self,node:&NodeKey)->Option<&mut Bank> {
        self.0.iter_mut().find(|bank|bank.get(node).is_some())
    }
    pub fn get_mut(&mut self,node:&NodeKey)->Option<Dirty<'_>> {
        Some(Dirty(self.bank(node)?,key(*node)))
    }
    pub(crate) fn keep(&mut self,arena:&FragmentArena,node:NodeKey,fragment:FragmentId,serial:u64) {
        self.keep_in(arena,node,fragment,serial,PER_LOAN);
    }
    fn keep_in(&mut self,arena:&FragmentArena,node:NodeKey,fragment:FragmentId,serial:u64,limit:usize) {
        let index=self.0.iter().position(|b|b.get(&node).is_some())
            .or_else(||self.0.iter().position(|b|count(&b.directory)<limit))
            .unwrap_or_else(||{self.0.push(Bank::default());self.0.len()-1});
        let bank=&mut self.0[index];
        let (code,token)=bank.change(1,key(node),fragment.0 as u64,serial);
        if code==2 {arena.retire_values(std::mem::take(&mut bank.loans[token]).retirement());}
        else {assert_eq!(code,1);}
    }
    pub fn overlay(&mut self,node:&NodeKey,child:usize) {
        if let Some(bank)=self.bank(node) {
            let (code,token)=bank.change(4,key(*node),0,0);
            assert_eq!(code,1);
            bank.loans[token].insert(child as u64,PER_LOAN);
        }
    }
    pub fn remove(&mut self,arena:&FragmentArena,node:&NodeKey) {
        if let Some(bank)=self.bank(node) {
            let (code,token)=bank.change(3,key(*node),0,0);
            assert_eq!(code,2);
            arena.retire_values(std::mem::take(&mut bank.loans[token]).retirement());
        }
    }
    pub fn clear(&mut self,arena:&FragmentArena) {
        if self.is_empty() {return;}
        let banks=std::mem::take(&mut self.0);
        arena.retire_steps(banks.into_iter().flat_map(|mut bank| {
            std::iter::from_fn(move || {
                let (code,token)=bank.change(5,0,0,0);
                if code==0 {return None;}
                let loan=std::mem::take(&mut bank.loans[token]);
                assert_eq!(k::la_bookmarks_clear(&mut [0;2],&[0]).unwrap(),1);
                Some(std::iter::once(()).chain(loan.retirement()))
            }).flatten()
        }));
    }
    pub fn is_empty(&self)->bool {
        self.0.iter().all(|b|k::la_bookmarks_is_empty(count(&b.directory) as u32).unwrap())
    }
}
