// Forward to the real guard and observe entry and release in the stock
// example. Production and both test targets keep bound.rs unmodified.
#[path="bound.rs"] mod real_bound;
mod bound {
    pub use crate::real_bound::*;
    pub(crate) struct Deeper(crate::real_bound::Deeper);
    impl Drop for Deeper {
        fn drop(&mut self){crate::samples::depth_trace(13,0)}
    }
    pub(crate) fn deeper()->Option<Deeper>{
        let v=crate::real_bound::deeper();
        crate::samples::depth_trace(11,v.is_some() as u32);v.map(Deeper)
    }
}
