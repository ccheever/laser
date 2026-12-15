// The mock stream and names log each call made by the pinned close
// method. A successful plan then exposes every prefix and injection.
mod closing {
use std::io;
use std::cell::RefCell;
thread_local! {static OPS: RefCell<Vec<u32>>=RefCell::default();}
fn record(op:u32){OPS.with_borrow_mut(|s|s.push(op));}
struct File;
struct Names;
struct Stream {open:bool,floor:bool}
struct Log{stream:Stream}
impl Stream {
    fn open(&self)->bool {record(1);self.open}
    fn close(&mut self,_:u64)->Option<(u64,Vec<u8>)>{
        record(5);self.floor.then_some((0,vec![]))
    }
}
impl Names {
    fn arm(&mut self){}
    fn barrier(&mut self,_:&File)->io::Result<()>{
        let last=OPS.with_borrow(|s|*s.last().unwrap());
        record(if last==2{3}else{7});Ok(())
    }
}
impl Log {
    fn cover(&mut self,_:&File,_:&mut Names)->io::Result<()>{record(2);Ok(())}
    fn settled(&mut self){record(4)}
    fn put(&mut self,_:&File,_:&mut Names,_:u64,_:Vec<u8>)->io::Result<()>{record(6);Ok(())}
    fn floored(&mut self){record(8)}
    ORIGINAL
}
pub fn run(replies:&[u8])->u32 {
    let open=replies.first()==Some(&1);
    let floor=replies.get(if open {4} else {1})==Some(&1);
    let mut log=Log{stream:Stream{open,floor}};
    log.close(&File,&mut Names,0).unwrap();
    let ops=OPS.take();
    if replies[..replies.len().min(ops.len())].contains(&2){return 9;}
    ops.get(replies.len()).copied().unwrap_or(0)
}
}
