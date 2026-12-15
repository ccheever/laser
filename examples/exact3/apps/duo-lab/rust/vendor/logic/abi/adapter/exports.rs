// The module that accepts a pointer also releases it. K sees only the
// pointer's integer value for null checks and never dereferences it.
#[macro_export]
macro_rules! export {
    ($data:ty, $new:expr) => {$crate::export!(@exports $data, $new, false);};
    ($data:ty, $new:expr, stateless) => {$crate::export!(@exports $data, $new, true);};
    (@exports $data:ty, $new:expr, $stateless:expr) => {
        #[no_mangle]
        pub extern "C" fn exact_logic_stateless()->u32{$crate::export_guard(1,$stateless as u64,0,0)}
        #[no_mangle]
        pub extern "C" fn exact_logic_abi()->u32{$crate::export_guard(0,0,0,0)}
        #[no_mangle]
        pub extern "C" fn exact_logic_create()->usize{
            Box::into_raw(Box::new($crate::Session::<$data>::new($new))) as usize
        }
        #[no_mangle]
        pub unsafe extern "C" fn exact_logic_destroy(s:usize){
            if $crate::export_guard(4,s as u64,0,0)!=0{unsafe{drop(Box::from_raw(s as *mut $crate::Session<$data>))}}
        }
        #[no_mangle]
        pub extern "C" fn exact_logic_alloc(len:u32)->usize{
            if $crate::export_guard(2,0,0,len)==0{return 0}
            Box::into_raw(vec![0u8;len as usize].into_boxed_slice()) as *mut u8 as usize
        }
        #[no_mangle]
        pub unsafe extern "C" fn exact_logic_dealloc(p:usize,len:u32){
            if $crate::export_guard(5,0,p as u64,len)!=0{
                unsafe{drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p as *mut u8,len as usize)))}
            }
        }
        #[no_mangle]
        pub unsafe extern "C" fn exact_logic_call(s:usize,p:usize,len:u32)->u32{
            if $crate::export_guard(3,s as u64,p as u64,len)==0{return 1}
            unsafe{(&mut *(s as *mut $crate::Session<$data>)).dispatch(std::slice::from_raw_parts(p as *const u8,len as usize)).is_err() as u32}
        }
        #[no_mangle]
        pub unsafe extern "C" fn exact_logic_output(s:usize)->usize{
            unsafe{(&*(s as *const $crate::Session<$data>)).output().as_ptr() as usize}
        }
        #[no_mangle]
        pub unsafe extern "C" fn exact_logic_output_len(s:usize)->u32{
            let len=unsafe{(&*(s as *const $crate::Session<$data>)).output().len()};
            $crate::export_guard(6,s as u64,0,<u32 as ::std::convert::TryFrom<usize>>::try_from(len).unwrap_or(0))
        }
    };
}
#[macro_export]
macro_rules! export_draw {
    ($data:ty) => {
        #[no_mangle]
        pub unsafe extern "C" fn exact_logic_draw(s: usize, p: usize, len: u32) -> u32 {
            if $crate::export_guard(3, s as u64, p as u64, len) == 0 {
                return 1;
            }
            unsafe {
                (&mut *(s as *mut $crate::Session<$data>))
                    .exported_draw(std::slice::from_raw_parts(p as *const u8, len as usize))
                    .is_err() as u32
            }
        }
    };
}
