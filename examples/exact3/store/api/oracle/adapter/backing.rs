extern "C" {
    fn PREFIX_create() -> *mut std::ffi::c_void;
    fn PREFIX_drop(owner: *mut std::ffi::c_void);
    fn PREFIX_reserve(owner: *mut std::ffi::c_void, sizes: *const u32) -> bool;
    fn PREFIX_view(owner: *mut std::ffi::c_void, index: u32, len: &mut u32) -> *mut u8;
    fn laser_PREFIX_plan(
        meta: Input<u64>,
        op: u32,
        x: u64,
        y: u64,
        sizes: Loan<u32>,
        code: &mut u32,
    ) -> u32;
}
#[derive(Debug)]
struct Backing(std::ptr::NonNull<std::ffi::c_void>);
// No thread-local resources. An exclusive borrow gates all owner mutations.
unsafe impl Send for Backing {}
unsafe impl Sync for Backing {}
impl Default for Backing {
    fn default() -> Self {
        Backing(std::ptr::NonNull::new(unsafe { PREFIX_create() }).expect("owner slot"))
    }
}
impl Drop for Backing {
    fn drop(&mut self) {
        unsafe { PREFIX_drop(self.0.as_ptr()) }
    }
}
impl Backing {
    fn prepare(&mut self, meta: &[u64], op: u32, x: usize, y: usize) -> Result<(), u32> {
        let mut sizes = [0; 3];
        let mut code = 0;
        assert_eq!(
            unsafe {
                laser_PREFIX_plan(
                    input(meta),
                    op,
                    x as u64,
                    y as u64,
                    loan(&mut sizes),
                    &mut code,
                )
            },
            0
        );
        if code != 0 {
            return Err(code);
        }
        if !unsafe { PREFIX_reserve(self.0.as_ptr(), sizes.as_ptr()) } {
            return Err(6);
        }
        Ok(())
    }
    fn view<T>(&self, index: u32) -> (*mut T, usize) {
        let mut n = 0;
        let p = unsafe { PREFIX_view(self.0.as_ptr(), index, &mut n) };
        let ptr = if n == 0 {
            std::ptr::NonNull::<T>::dangling().as_ptr()
        } else {
            std::ptr::NonNull::new(p).expect("arena view").as_ptr().cast()
        };
        (ptr, n as usize)
    }
    fn bytes(&self) -> &[u8] {
        let (ptr, n) = self.view(0);
        unsafe { std::slice::from_raw_parts(ptr, n) }
    }
    fn loans(&mut self) -> (&mut [u8], &mut [u64], &mut [u8]) {
        let (p, n) = self.view(0);
        let (q, m) = self.view(1);
        let (r, l) = self.view(2);
        // K declares the three arenas separately, in this order.
        unsafe {
            (
                std::slice::from_raw_parts_mut(p, n),
                std::slice::from_raw_parts_mut(q, m),
                std::slice::from_raw_parts_mut(r, l),
            )
        }
    }
}
