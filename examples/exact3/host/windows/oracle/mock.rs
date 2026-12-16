// Test-only implementations of the Win32 imports. Use the actual declarations
// to check each signature, including the calling convention and return type.
#![allow(non_snake_case)]
use std::{
    cell::RefCell,
    ffi::c_void,
    ptr::null_mut,
    sync::atomic::{AtomicU32, Ordering},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{HiDpi::*, WindowsAndMessaging::*},
};
mod api {
    pub use windows_sys::Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::*, Ole::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    };
}
macro_rules! mock {
    ($name:ident($($arg:ident:$ty:ty),*) -> $ret:ty $body:block) => {
        const _:unsafe extern "system" fn($($ty),*) -> $ret = api::$name;
        #[no_mangle]
        unsafe extern "system" fn $name($($arg:$ty),*) -> $ret $body
    }
}
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Trace {
    pub calls: u64,
    pub window: Vec<u32>,
    pub saved: isize,
    pub bits: u32,
    pub stage: u32,
    pub rect: [i32; 5],
    pub bitmap: [u32; 9],
    pub paints: Vec<u32>,
    pub argc: [i32; 4],
    step: bool,
}
thread_local! {static TRACE: RefCell<Trace>=RefCell::default();}
pub fn reset(saved: isize, bits: u32, stage: u32) {
    TRACE.with(|s| {
        *s.borrow_mut() = Trace {
            saved,
            bits,
            stage,
            ..Trace::default()
        }
    });
}
pub fn take() -> Trace {
    TRACE.with(|s| s.take())
}
fn edit<T>(f: impl FnOnce(&mut Trace) -> T) -> T {
    TRACE.with(|s| f(&mut s.borrow_mut()))
}
fn call(code: u64) {
    edit(|t| t.calls = (t.calls << 5) | code);
}
fn stage(code: u32) -> bool {
    edit(|t| {
        t.window.push(code);
        t.stage != code
    })
}
fn paint(code: u32) -> bool {
    edit(|t| {
        t.paints.push(code);
        t.stage != code
    })
}
fn handle(good: bool) -> HWND {
    if good {
        1usize as HWND
    } else {
        null_mut()
    }
}
pub static STOP: AtomicU32 = AtomicU32::new(0);
pub static FAIL_PAINT: AtomicU32 = AtomicU32::new(0);
mock!(OleInitialize(_p:*const c_void)->i32 { if !stage(1){0x80010106u32 as i32}else if edit(|s|s.stage==21){0x8007000eu32 as i32}else{1} });
mock!(OleUninitialize()->() {stage(15);});
mock!(SetThreadDpiAwarenessContext(_v:DPI_AWARENESS_CONTEXT)->DPI_AWARENESS_CONTEXT {handle(stage(2))});
mock!(GetModuleHandleW(_s:*const u16)->HMODULE {handle(true)});
mock!(LoadCursorW(_i:HINSTANCE,_s:*const u16)->HCURSOR {handle(true)});
mock!(RegisterClassW(c:*const WNDCLASSW)->u16 { (stage(3) && (*c).lpfnWndProc.is_some()) as u16 });
mock!(CreateWindowExW(_ex:u32,_class:*const u16,_title:*const u16,style:u32,_x:i32,_y:i32,w:i32,h:i32,_parent:HWND,_menu:HMENU,_instance:HINSTANCE,_p:*const c_void)->HWND {
    edit(|s|s.argc=[style as i32,w,h,0]);handle(stage(4))
});
mock!(SetLastError(_v:u32)->() {});
mock!(GetLastError()->u32 {edit(|t|(t.stage==5) as u32)});
mock!(SetWindowLongPtrW(_h:HWND,_index:i32,value:isize)->isize {
    if value==0 {call(4)} else {stage(5);}
    edit(|s|std::mem::replace(&mut s.saved,value))
});
mock!(GetWindowLongPtrW(_h:HWND,_index:i32)->isize {call(1);edit(|s|s.saved)});
mock!(DestroyWindow(_h:HWND)->i32 {stage(13);1});
mock!(UnregisterClassW(_s:*const u16,_i:HINSTANCE)->i32 {stage(14);1});
mock!(GetClientRect(_h:HWND,r:*mut RECT)->i32 {(*r).right=64; (*r).bottom=48; stage(6) as i32});
mock!(ShowWindow(_h:HWND,n:i32)->i32 {edit(|s|s.argc[3]=n);stage(7);1});
mock!(GetMessageW(m:*mut MSG,_h:HWND,_lo:u32,_hi:u32)->i32 {
    if !stage(9) {return -1}
    edit(|s|{if !s.step {s.step=true;return 1} (*m).wParam=(s.stage==19) as usize;0})
});
mock!(TranslateMessage(_m:*const MSG)->i32 {stage(10);1});
mock!(DispatchMessageW(_m:*const MSG)->isize {stage(11);0});
mock!(PostMessageW(_h:HWND,msg:u32,_w:usize,_l:isize)->i32 { STOP.store(msg,Ordering::SeqCst);1 });
mock!(DefWindowProcW(_h:HWND,_msg:u32,_w:usize,_l:isize)->isize {call(2);71});
mock!(PostQuitMessage(n:i32)->() {call(3);edit(|s|s.rect[4]=n)});
mock!(BeginPaint(_h:HWND,_p:*mut PAINTSTRUCT)->HDC {call(5);handle(true)});
mock!(EndPaint(_h:HWND,_p:*const PAINTSTRUCT)->i32 {call(6);1});
mock!(SetWindowPos(_h:HWND,_after:HWND,x:i32,y:i32,w:i32,h:i32,flags:u32)->i32 {
    call(7);edit(|s|s.rect=[x,y,w,h,flags as i32]);1
});
mock!(SetCapture(_h:HWND)->HWND {call(8);null_mut()});
mock!(GetCapture()->HWND {call(9);handle(edit(|t|t.bits&64!=0))});
mock!(ReleaseCapture()->i32 {call(10);1});
mock!(ScreenToClient(_h:HWND,p:*mut POINT)->i32 {
    call(11);(*p).x-=3;(*p).y+=4;edit(|s| (s.bits&128!=0) as i32)
});
mock!(GetKeyState(v:i32)->i16 {
    let n=match v {16=>0,17=>1,18=>2,91=>3,92=>4,_=>5};
    call(12+n);
    edit(|s| if s.bits&(1<<n)!=0 {i16::MIN} else {(s.bits>>8) as i16 & 1})
});
mock!(GetDC(_h:HWND)->HDC {handle(paint(1) && FAIL_PAINT.load(Ordering::SeqCst)==0)});
mock!(SetDIBitsToDevice(_dc:HDC,_x:i32,_y:i32,w:u32,h:u32,_sx:i32,_sy:i32,_first:u32,lines:u32,_bits:*const c_void,info:*const BITMAPINFO,color:u32)->i32 {
    let b=(*info).bmiHeader;
    edit(|s|s.bitmap=[b.biSize,b.biWidth as u32,b.biHeight as u32,b.biPlanes as u32,b.biBitCount as u32,b.biCompression,w,h,lines|color]);
    if !paint(2) || edit(|t|t.stage==4){0}else{h as i32}
});
mock!(ReleaseDC(_h:HWND,_dc:HDC)->i32 {paint(3);1});
mock!(IsIconic(_h:HWND)->i32 {paint(4);edit(|s|(s.stage==4) as i32)});
