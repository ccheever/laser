// The recorder lends an SDK object for each invocation. Each successful
// retain clones its token, so a leaked or duplicated retain is observable.
use std::{marker::PhantomData, sync::Arc};

struct MTLCommandBufferStatus(u64);
impl MTLCommandBufferStatus {
    const Completed: Self = Self(4);
}
struct NSError(&'static str);
mod objc2_foundation {
    pub(super) use super::NSError;
}
fn native<T>(label: &str, run: impl FnOnce() -> T) -> Result<T, String> {
    assert_eq!(label, "complete pipeline");
    Ok(run())
}
fn error_text(error: Option<&NSError>) -> String {
    error.map_or("missing", |e| e.0).into()
}
mod block2 {
    pub struct RcBlock<F>(std::sync::Arc<F>);
    impl<F> RcBlock<F> {
        pub fn new(f: F) -> Self {
            Self(std::sync::Arc::new(f))
        }
        pub fn as_ptr(block: &Self) -> &F {
            &block.0
        }
    }
}

trait MTLRenderPipelineState: std::fmt::Debug {}
trait MTLDevice {}
#[derive(Debug)]
struct ProtocolObject<T: ?Sized>(Arc<u32>, PhantomData<fn(&T)>);
type Obj<T> = ProtocolObject<T>;

struct Retained;
impl Retained {
    unsafe fn retain<T: ?Sized>(ptr: *mut ProtocolObject<T>) -> Option<Obj<T>> {
        // SAFETY: the device holds the borrowed state until completion returns.
        unsafe { ptr.as_ref() }.map(|obj| ProtocolObject(obj.0.clone(), PhantomData))
    }
}
struct MTLRenderPipelineDescriptor(&'static [u32]);
impl ProtocolObject<dyn MTLDevice> {
    fn newRenderPipelineStateWithDescriptor_completionHandler(
        &self,
        descriptor: &MTLRenderPipelineDescriptor,
        complete: &impl Fn(*mut ProtocolObject<dyn MTLRenderPipelineState>, *mut NSError),
    ) {
        let mut state = ProtocolObject(self.0.clone(), PhantomData);
        let mut error = NSError("failed");
        for response in descriptor.0 {
            match response {
                0 => complete(&mut state, std::ptr::null_mut()),
                1 => complete(std::ptr::null_mut(), &mut error),
                2 => complete(std::ptr::null_mut(), std::ptr::null_mut()),
                _ => unreachable!(),
            }
        }
    }
}
