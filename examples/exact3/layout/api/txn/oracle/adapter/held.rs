// Two u64 header words followed by K's three-word Patricia nodes.
#[derive(Default)]
pub(super) struct TxnMarks(Vec<u64>);
impl TxnMarks {
    pub(super) fn len(&self)->usize {self.0.get(1).copied().unwrap_or(0) as usize}
    fn change(&mut self,k:NodeKey,insert:bool)->bool {
        loop {
            let reply=txn_k::la_txn_mark(&mut self.0,insert,k.index,k.generation).unwrap();
            match reply {
                0=>return false,1=>return true,
                n if n>>32!=0=>self.0.resize((n>>32) as usize,0),
                _=>panic!("mark table exhausted")
            }
        }
    }
    fn insert(&mut self,k:NodeKey)->bool {self.change(k,true)}
    fn contains(&mut self,k:&NodeKey)->bool {self.change(*k,false)}
    fn retire(&mut self,arena:&FragmentArena,chunks:u32) {
        if chunks!=0 {
            let mut loan=core::mem::take(&mut self.0);
            arena.retire_values((0..chunks).rev().map(move |n|loan.truncate(n as usize*768+2)));
        }
    }
}
struct HeldMarks {
    arena:FragmentArena,
    keys:[txn_k::LaValidationKey;1],
    queued:TxnMarks,
    solved_roots:TxnMarks,
    closed:bool,
}
impl HeldMarks {
    fn reclaim(&mut self) {
        if self.closed {return;}
        self.closed=true;
        let mut chunks=[0;2];
        assert!(txn_k::la_txn_close_marks(&self.keys,&mut self.queued.0,&mut self.solved_roots.0,&mut chunks).unwrap());
        let mut ops=txn_k::la_txn_review_drop(1,0).unwrap();
        while ops!=0 {
            match ops&255 {
                1=>self.queued.retire(&self.arena,chunks[0]),
                2=>self.solved_roots.retire(&self.arena,chunks[1]),
                _=>unreachable!()
            }
            ops>>=8;
        }
    }
}
impl Drop for HeldMarks {fn drop(&mut self){self.reclaim();}}

struct HeldFragment(FragmentArena,FragmentId);
impl Drop for HeldFragment {
    fn drop(&mut self) {
        if txn_k::la_txn_review_drop(2,0).unwrap()==3 {self.0.release(self.1);}
    }
}

// Only the solver discriminant and typed intrinsic view need a Rust
// projection. Box IDs and space IDs live solely in the parked K rows.
struct HeldAnswers {
    arena:FragmentArena,
    keys:[txn_k::LaValidationKey;1],
    rows:[txn_k::LaHeldAnswer;6],
    questions:usize,
    views:Vec<(Solver,Option<alloc::rc::Rc<IntrinsicAnswer>>)>,
}
impl HeldAnswers {
    fn push(&mut self,solver:Solver,entry:ObservedAnswer) {
        let mut planes=[0;12];
        let i=self.views.len();
        let (tag,value,view)=match entry {
            ObservedAnswer::Layout{space,fragment}=>(u64::from(fragment.0),space.0.into(),None),
            ObservedAnswer::Measure{space,fragment}=>((1u64<<32)|u64::from(fragment.0),space.0.into(),None),
            ObservedAnswer::Intrinsic(a)=>(2u64<<32,a.input.epoch.0,Some(a)),
        };
        planes[i]=tag;
        planes[self.questions+i]=value;
        assert!(txn_k::la_txn_held(&self.keys,self.questions as u32,i as u32,false,&mut self.rows,&mut planes).unwrap());
        self.views.push((solver,view));
    }
    fn take(&mut self)->Vec<(Solver,ObservedAnswer)> {
        let views=core::mem::take(&mut self.views);
        if views.is_empty() {return Vec::new();}
        let mut planes=[0;12];
        assert!(txn_k::la_txn_held(&self.keys,self.questions as u32,views.len() as u32,true,&mut self.rows,&mut planes).unwrap());
        views.into_iter().enumerate().map(|(i,(solver,view))|{
            let fragment=FragmentId(planes[i] as u32);
            let value=planes[self.questions+i];
            let space=SpaceId(value as u32);
            let answer=match planes[i]>>32 {
                0=>ObservedAnswer::Layout{space,fragment},
                1=>ObservedAnswer::Measure{space,fragment},
                2=>{
                    let mut a=view.unwrap();
                    alloc::rc::Rc::make_mut(&mut a).input.epoch=Epoch(value);
                    ObservedAnswer::Intrinsic(a)
                }
                _=>unreachable!()
            };
            (solver,answer)
        }).collect()
    }
}
impl Drop for HeldAnswers {
    fn drop(&mut self) {
        let mut held=self.take().into_iter();
        while txn_k::la_txn_review_drop(3,held.len().try_into().unwrap()).unwrap()==4 {
            held.next().unwrap().1.release(&self.arena);
        }
    }
}
