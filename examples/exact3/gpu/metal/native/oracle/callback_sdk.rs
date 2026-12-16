use std::panic::AssertUnwindSafe;

thread_local! {
    static LOG: Cell<Option<bool>> = const { Cell::new(None) };
    static MAIN: Cell<bool> = const { Cell::new(false) };
    static POST: Cell<bool> = const { Cell::new(false) };
}
#[derive(PartialEq)]
struct MTLCommandBufferStatus(u64);
impl MTLCommandBufferStatus {
    const Completed: Self = Self(4);
}
type Cmd = ProtocolObject<dyn MTLCommandBuffer>;
type Drawable = ProtocolObject<dyn MTLDrawable>;
type CompletedHandler = block2::RcBlock<dyn Fn(NonNull<Cmd>)>;
type PresentedHandler = block2::RcBlock<dyn Fn(NonNull<Drawable>)>;

struct Marker;
impl Marker {
    fn new() -> Option<Self> {
        MAIN.get().then_some(Self)
    }
}
mod dispatch2 {
    pub struct DispatchQueue;
    impl DispatchQueue {
        pub fn main() -> Self {
            Self
        }
        pub fn exec_async(self, work: impl FnOnce() + Send + 'static) {
            assert!(!super::POST.replace(true));
            let was = super::MAIN.replace(true);
            work();
            super::MAIN.set(was);
        }
    }
}
trait MTLCommandBuffer {
    fn addCompletedHandler(&self, handler: *const dyn Fn(NonNull<Cmd>));
    fn status(&self) -> MTLCommandBufferStatus;
}
impl MTLCommandBuffer for u64 {
    fn addCompletedHandler(&self, handler: *const dyn Fn(NonNull<Cmd>)) {
        let cmd = &ProtocolObject(*self) as &Cmd;
        // SAFETY: the caller keeps its block live until this method returns.
        unsafe { (*handler)(NonNull::from(cmd)) }
    }
    fn status(&self) -> MTLCommandBufferStatus {
        MTLCommandBufferStatus(*self)
    }
}
trait MTLDrawable {
    fn addPresentedHandler(&self, handler: *const dyn Fn(NonNull<Drawable>));
    fn supported(&self) -> bool;
    fn drawableID(&self) -> usize;
    fn presentedTime(&self) -> f64;
}
impl MTLDrawable for bool {
    fn addPresentedHandler(&self, handler: *const dyn Fn(NonNull<Drawable>)) {
        assert!(*self);
        let shown = &ProtocolObject(*self) as &Drawable;
        // SAFETY: the caller keeps its block live until this method returns.
        unsafe { (*handler)(NonNull::from(shown)) }
    }
    fn supported(&self) -> bool {
        *self
    }
    fn drawableID(&self) -> usize {
        42
    }
    fn presentedTime(&self) -> f64 {
        0.75
    }
}
fn native<T>(operation: &str, work: impl FnOnce() -> T) -> Result<T, String> {
    assert_eq!(operation, "read presented drawable");
    Ok(work())
}
fn record(value: Result<(usize, f64), String>) {
    assert_eq!(value.unwrap(), (42, 0.75));
    assert!(LOG.replace(Some(true)).is_none(), "duplicate delivery");
}
fn additional_checks() {
    MAIN.set(false);
    POST.set(false);
    LOG.set(None);
    adapter::on_main(|_| LOG.set(Some(MAIN.get())));
    assert!(POST.get() && LOG.get().unwrap() && !MAIN.get());

    LOG.set(None);
    let handler = adapter::presented_handler(record);
    let shown = &ProtocolObject(true) as &Drawable;
    handler(NonNull::from(shown));
    handler(NonNull::from(shown));
    assert_eq!(LOG.get(), Some(true));

    LOG.set(None);
    adapter::on_completed(&ProtocolObject(5u64), |ok| LOG.set(Some(ok)));
    assert_eq!(LOG.get(), Some(false));
    let flag = Arc::new(AtomicBool::default());
    adapter::on_presented(&ProtocolObject(5u64), &ProtocolObject(false), flag.clone());
    assert!(!flag.load(Ordering::Acquire));
    adapter::record_presented(&ProtocolObject(false), |r| {
        assert_eq!(r.unwrap_err(), "drawable has no presented handler");
        LOG.set(None);
    });
    assert_eq!(LOG.get(), None);
}
