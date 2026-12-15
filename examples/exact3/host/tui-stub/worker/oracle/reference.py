w="worker.rs"
rust="""
use std::{cell::Cell,collections::{HashSet,HashMap}, sync::{Mutex,atomic::{AtomicUsize,Ordering}}};
type Ticket=u64;
struct Capability(Ticket);
impl Capability {fn ticket(&self)->Ticket{self.0}}
struct Call<T>{source:String, capability:T}
enum WorkerCmd {Call{call:Call<Capability>,is_mutation:bool}}
enum HostEvent{Wake}
struct Sender;
impl Sender {fn send<T>(&self,_:T){}}
struct Wake(Cell<bool>);
impl Wake {fn signal(&self){self.0.set(true)}}
""" + part(w,"#[derive(Default)]\nstruct CoalescerState","struct PendingPromise") + """
struct Bridge {
    coalescer:Mutex<CoalescerState>,pending_replies:AtomicUsize,wake:Wake,
    valid_resource_sources:Mutex<HashSet<String>>,mutation_sources:HashSet<String>,
    cmd_tx:Sender,event_wake_tx:Sender,
}
impl Bridge {
""" + part(w,"    fn dispatch_async(","    fn drain_replies(") + part(w,"    fn take_refresh_sources(","    #[cfg(unix)]") + part(w,"    fn has_engine_work(","    fn surfaces(") + part(w,"    pub fn has_in_flight_or_dirty(","impl Drop for TsWorkerBridge") + """
struct Host {busy:bool,quit:bool}
impl Host {
    fn calls(&self)->&Self{self}
    fn has_in_flight_or_dirty(&self)->bool{self.busy}
    fn should_quit(&self)->bool{self.quit}
}
struct Instant;
impl Instant {fn now()->u32{1}}
fn poll(host:Host,deadline:u32)->Result<(),String>{
""" + part(w,"        if !host.calls().has_in_flight_or_dirty()", "        thread::sleep(") + """
Err("retry".into())
}
"""
faults=[("cell[0]-=1","cell[0]-=0"),("selected=valid","selected=not valid"),("cell[2]=1","cell[2]=0"),
        ("pending or dirty","pending and dirty"),("not busy or quit","not busy and quit")]
