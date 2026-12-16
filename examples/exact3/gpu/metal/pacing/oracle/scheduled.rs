// Compile the pinned schedule body with an observing SDK loan. Only the
// Apple branch selected by the host Rust target is an SDK comparison.

use super::{Arc, Shared, LinkConfig, CAMetalLayer};
use super::super::{CAFrameRateRange, frame_rate};
use std::cell::Cell;
type Retained<T> = Box<T>;
struct LinkDelegate;
impl LinkDelegate {
    fn alloc() -> Self { Self }
    fn set_ivars(self, _: Arc<Shared>) -> Self { self }
}
macro_rules! msg_send {
    (super($d:ident), init) => { Box::new($d) };
}
struct ProtocolObject;
impl ProtocolObject {
    fn from_ref(_: &LinkDelegate) -> Self { Self }
}
struct NSRunLoop;
impl NSRunLoop {
    fn currentRunLoop() -> Self { Self }
}
const NSDefaultRunLoopMode: () = ();
#[derive(Default)]
struct CAMetalDisplayLink {
    rate: Cell<Option<[u32;3]>>,
    latency: Cell<Option<u32>>,
    paused: Cell<Option<bool>>,
}
impl CAMetalDisplayLink {
    fn alloc() -> Self { Self::default() }
    fn initWithMetalLayer(this:Self,_:&CAMetalLayer) -> Self { this }
    fn setDelegate(&self,_:Option<ProtocolObject>) {}
    fn setPreferredFrameRateRange(&self,r:CAFrameRateRange) {
        self.rate.set(Some([r.minimum,r.maximum,r.preferred].map(f32::to_bits)));
    }
    fn setPreferredFrameLatency(&self,f:f32) { self.latency.set(Some(f.to_bits())); }
    fn setPaused(&self,b:bool) { self.paused.set(Some(b)); }
    fn addToRunLoop_forMode(&self,_:&NSRunLoop,_:()) {}
    fn invalidate(&self) {}
}
enum ActiveLink { Metal(CAMetalDisplayLink, Retained<LinkDelegate>) }
fn native<T>(_:&str,f:impl FnOnce()->T) -> Result<T,String> { Ok(f()) }
include!("schedule.rs");

pub(super) fn observe(c:LinkConfig) -> (u32,u32,u32,u32,u32,u32) {
    // A CA link is reachable only on iOS/tvOS. Check the typed projection
    // separately on this host. The live window uses the Metal branch.
    if c.use_ca_link {
        return (frame_rate(c.rate).preferred.to_bits(),c.rate.is_some().into(),0,0,1,c.paused.into());
    }
    let ActiveLink::Metal(link,_)=schedule(&CAMetalLayer,&Arc::default(),c).unwrap();
    let range=link.rate.get().unwrap();
    assert_eq!(range,[range[0];3]);
    let latency=link.latency.get();
    (range[0],c.rate.is_some().into(),latency.unwrap_or(0),latency.is_some().into(),0,link.paused.get().unwrap().into())
}
