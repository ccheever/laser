// Exercise both real pump bodies over the same scripted effects. Compare
// call order as well as results, including work retained across turns.
use std::sync::mpsc::TrySendError;
use std::cell::RefCell;
#[derive(Clone, Debug, PartialEq)]
enum DrawFailure { Unavailable(String) }
#[derive(Clone, Debug, PartialEq)]
enum Reply { Drawn(Result<(),DrawFailure>) }
#[derive(Clone, Debug, PartialEq)]
struct Request { capability:u64 }
#[derive(Clone, Debug, PartialEq)]
enum DrawWork { Retire(u64), Draw(Request) }
#[derive(Default,Clone,Debug,PartialEq)]
struct Worker {
    posts:Vec<DrawWork>,
    plan:VecDeque<u8>,
}
impl Worker {
    fn post(&mut self,item:DrawWork)->Result<(),TrySendError<DrawWork>> {
        self.posts.push(item.clone());
        match self.plan.pop_front(){
            Some(1)=>Err(TrySendError::Full(item)),
            Some(2)=>Err(TrySendError::Disconnected(item)),
            _=>Ok(())
        }
    }
    fn room(&self)->usize { self.posts.len() }
}
#[derive(Default,Clone,Debug,PartialEq)]
struct Interim {
    retire:Vec<u64>,
    draws:Vec<Request>,
    fail:bool,
    room:Vec<usize>,
    deliveries:Vec<(u64,Reply)>,
}
impl Interim {
    fn deliver(&mut self,c:&u64,r:Reply){self.deliveries.push((*c,r));}
    fn take_draw_retirements(&mut self)->Vec<u64>{std::mem::take(&mut self.retire)}
    fn draw_queue_room(&mut self,r:usize){self.room.push(r);}
    fn take_draws(&mut self)->Result<Vec<Request>,String>{
        if self.fail {Err("draws".into())} else {Ok(std::mem::take(&mut self.draws))}
    }
}
#[derive(Default,Clone,Debug,PartialEq)]
struct Replies(VecDeque<(u64,Reply)>);
impl Replies {
    fn try_recv(&mut self)->Result<(u64,Reply),()>{self.0.pop_front().ok_or(())}
}
#[derive(Default)]
struct Stock {
    replies:Replies,worker:Worker,retirements:VecDeque<u64>,work:[usize;5],
}
struct Adapted {
    replies:Replies,worker:Worker,state:RefCell<worker::host::Session>,
}
impl Stock {
    // INSERT STOCK
}
impl Adapted {
    // INSERT ADAPTER
}
fn compare_pumps(rounds:u64){
    let mut a=Stock::default();
    let mut state=worker::host::Session::new(1).unwrap();
    state.create(0).unwrap();
    let mut job=[0;5];
    assert_eq!(state.pump(0,0,0,&[],&mut job).unwrap(),-2);
    assert!(state.open(0,1,7).unwrap());
    assert_eq!(state.pump(0,0,0,&[],&mut job[..4]).unwrap(),-2);
    assert_eq!(state.pump(0,0,0,&[],&mut job).unwrap(),1);
    assert_eq!(job,[501,7,1,1,0]);
    for pos in 0..4 {
        let mut other=job;
        other[pos]^=1;
        assert_eq!(state.pump(0,0,0,&[],&mut other).unwrap(),-2);
    }
    for status in [-2,2] {assert_eq!(state.pump(0,status,0,&[],&mut job).unwrap(),-2);}
    assert_eq!(state.pump(0,0,0,&[],&mut [0;5]).unwrap(),-2);
    for next in [502,504,505] {
        assert_eq!(state.pump(0,0,0,&[],&mut job).unwrap(),1);
        assert_eq!(job[0],next);
    }
    assert_eq!(state.pump(0,0,0,&[],&mut job).unwrap(),0);
    let mut b=Adapted{worker:Worker::default(),replies:Replies::default(),state:RefCell::new(state)};
    for i in 0..rounds {
        let mut e=Interim::default();
        e.fail=i%11==7;
        e.retire=(0..i%4).map(|j|i*100+j).collect();
        e.draws=(0..(i/3)%5).map(|j|Request{capability:i+j}).collect();
        let mut f=e.clone();
        a.worker.posts.clear();
        a.worker.plan=(0..8).map(|j|((i/3u64.pow(j))%3) as u8).collect();
        b.worker=a.worker.clone();
        a.replies.0=(0..(i/5)%4).map(|j|(i+j,Reply::Drawn(Ok(())))).collect();
        b.replies=a.replies.clone();
        assert_eq!(a.pump(&mut e),b.pump(&mut f),"pump {i}");
        assert_eq!(e,f);
        assert_eq!(a.worker,b.worker);
        assert_eq!(a.replies,b.replies);
        let s=b.state.get_mut();
        assert_eq!(s.count(0).unwrap() as usize,a.retirements.len());
        assert_eq!(s.front(0).unwrap(),a.retirements.front().copied().unwrap_or(0));
        let mut work=[0;5];
        assert!(s.work(0,&mut work).unwrap());
        assert_eq!(work,a.work.map(|n|n as u64));
    }
}
fn compare_overflow(){
    use std::panic::{catch_unwind,AssertUnwindSafe};
    let mut a=Stock::default();
    let mut state=worker::host::Session::new(1).unwrap();
    state.create(0).unwrap();
    assert!(state.open(0,1,7).unwrap());
    let mut b=Adapted{worker:Worker::default(),replies:Replies::default(),state:RefCell::new(state)};
    a.work[3]=usize::MAX;
    b.charge(3,usize::MAX);
    let rust=catch_unwind(AssertUnwindSafe(||a.work[3]+=std::hint::black_box(1)));
    let k=catch_unwind(AssertUnwindSafe(||b.charge(3,1)));
    assert_eq!(rust.is_err(),k.is_err());
    let mut work=[0;5];
    assert!(b.state.get_mut().work(0,&mut work).unwrap());
    assert_eq!(a.work.map(|x|x as u64),work);
    a.work[1]=usize::MAX;
    b.charge(1,usize::MAX);
    let mut e=Interim::default();
    let mut f=e.clone();
    a.replies.0.push_back((7,Reply::Drawn(Ok(()))));
    b.replies=a.replies.clone();
    let rust=catch_unwind(AssertUnwindSafe(||a.pump(&mut e)));
    let k=catch_unwind(AssertUnwindSafe(||b.pump(&mut f)));
    assert_eq!(rust.is_err(),k.is_err());
    assert_eq!(a.pump(&mut e),b.pump(&mut f));
    assert_eq!(e,f);
    assert!(b.state.get_mut().work(0,&mut work).unwrap());
    assert_eq!(a.work.map(|x|x as u64),work);
}
