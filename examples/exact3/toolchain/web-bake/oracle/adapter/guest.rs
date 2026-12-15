mod selected;
use selected::{source_data, SourceData};
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::mem::{align_of, size_of};

#[repr(C)]
struct Bytes {
    ptr: u32,
    len: u32,
}
unsafe extern "C" {
    fn laser_wb_open(size: u32, align: u32, result: &mut u64) -> u32;
    fn laser_wb_alloc(len: u32, result: &mut u64) -> u32;
    fn laser_wb_free(ptr: u32, len: u32, result: &mut u64) -> u32;
    fn laser_wb_give(ptr: u32, len: u32, result: &mut u64) -> u32;
    fn laser_wb_answer(input: Bytes, result: &mut u64) -> u32;
}
fn allocate(layout: u64) -> u32 {
    assert_ne!(layout, 0);
    let (size, align) = ((layout >> 32) as usize, layout as u32 as usize);
    if size == 0 {
        return align as u32;
    }
    let p = unsafe { alloc_zeroed(Layout::from_size_align(size, align).unwrap()) };
    assert!(!p.is_null());
    p as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn open() -> u32 {
    let mut r = 0;
    unsafe {
        assert_eq!(
            laser_wb_open(
                size_of::<SourceData>() as u32,
                align_of::<SourceData>() as u32,
                &mut r
            ),
            0
        );
        let ptr = allocate(r);
        (ptr as *mut SourceData).write(source_data());
        ptr
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: u32) -> u32 {
    let mut r = 0;
    assert_eq!(unsafe { laser_wb_alloc(len, &mut r) }, 0);
    allocate(r)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(ptr: u32, len: u32) {
    let mut r = 0;
    assert_eq!(unsafe { laser_wb_free(ptr, len, &mut r) }, 0);
    if r != 0 {
        unsafe {
            dealloc(
                r as u32 as *mut u8,
                Layout::array::<u8>((r >> 32) as usize).unwrap(),
            )
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn answer(data: u32, ptr: u32, len: u32) -> u64 {
    let mut r = 0;
    assert_eq!(unsafe { laser_wb_answer(Bytes { ptr, len }, &mut r) }, 0);
    assert_ne!(r, 0);
    let input = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let end = r as u32 as usize + (r >> 32) as usize;
    let name = std::str::from_utf8(&input[r as u32 as usize..end]).unwrap();
    let exact_plan::Value::List(args) = exact_plan::Value::from_bytes(&input[end..]).unwrap()
    else {
        panic!()
    };
    let app = unsafe { &mut *(data as *mut SourceData) };
    let reply = app
        .query(name, &args)
        .unwrap()
        .to_bytes()
        .into_boxed_slice();
    let size = reply.len() as u32;
    assert_eq!(
        unsafe { laser_wb_give(Box::into_raw(reply) as *mut u8 as u32, size, &mut r) },
        0
    );
    r
}
