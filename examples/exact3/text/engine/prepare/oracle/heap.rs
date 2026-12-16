static NATIVE: AtomicUsize=AtomicUsize::new(0);
static NATIVE_PEAK: AtomicUsize=AtomicUsize::new(0);
static PEAK: AtomicUsize=AtomicUsize::new(0);
fn sample_heap(){
    let n=NATIVE.load(Ordering::Relaxed);
    NATIVE_PEAK.fetch_max(n,Ordering::Relaxed);
    PEAK.fetch_max(n+LIVE_BYTES.load(Ordering::Relaxed),Ordering::Relaxed);
}
#[no_mangle]
pub extern "C" fn prep_resize(old:usize,new:usize) {
    NATIVE.fetch_sub(old,Ordering::Relaxed);
    NATIVE.fetch_add(new,Ordering::Relaxed);
    sample_heap();
}
fn reset_peak(){
    assert_eq!(NATIVE.load(Ordering::Relaxed),0);
    NATIVE_PEAK.store(0,Ordering::Relaxed);
    PEAK.store(LIVE_BYTES.load(Ordering::Relaxed),Ordering::Relaxed);
}
fn measure_peak(before:usize)->[usize;2]{
    assert_eq!(NATIVE.load(Ordering::Relaxed),0);
    [PEAK.load(Ordering::Relaxed)-before,NATIVE_PEAK.load(Ordering::Relaxed)]
}
