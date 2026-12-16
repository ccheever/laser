// Build the original Android-only module against a property service double.
extern crate self as exact_android_shell;
extern crate self as exact_game_android;
extern crate self as exact_game_host;
extern crate self as exact_gpu_vulkan;
extern crate self as libc;
thread_local! {
    static EFFECTS: std::cell::RefCell<Vec<u8>>=Default::default();
    static VM: std::cell::Cell<*mut ()>=std::cell::Cell::new(std::ptr::null_mut());
    static RC: std::cell::Cell<i32>=const {std::cell::Cell::new(0)};
}
fn effect(id:u8){EFFECTS.with_borrow_mut(|v|v.push(id))}
pub mod android {
    pub type RawJavaVm = ();
    pub unsafe fn register<T>(vm:*mut ()) -> i32 {
        assert_eq!(super::VM.get(),vm);
        assert_eq!(std::any::type_name::<T>(),std::any::type_name::<super::HostedProduct<super::App>>());
        super::effect(6);
        super::RC.get()
    }
}
pub struct HostedProduct<T>(T);
pub trait Library {}
struct App;
impl Library for App {}
pub struct Owner(*mut ());
impl Clone for Owner {
    fn clone(&self)->Self{effect(1);Owner(self.0)}
}
impl Drop for Owner {
    fn drop(&mut self){effect(4)}
}
impl Owner {
    pub fn ptr(&self) -> *mut () {
        effect(2);
        self.0
    }
}
pub struct AndroidWindow(*mut ());
impl AndroidWindow {
    pub unsafe fn from_owned_raw(ptr:*mut ()) -> Self {
        effect(3);
        Self(ptr)
    }
}
impl Drop for AndroidWindow {
    fn drop(&mut self){effect(5)}
}
fn generated_bridge(){
    use std::fmt::Write;
    let mut seed=433u32;
    let mut output=String::new();
    let mut backing=[0u32;67];
    for i in 0..4096 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let id=(seed%67) as usize;
        let ptr=std::ptr::from_mut(&mut backing[id]).cast();
        let owner=Owner(ptr);
        let window=original::android_window(&owner);
        assert_eq!(window.0,ptr);
        if i%2==0{drop(owner);drop(window)}else{drop(window);drop(owner)}
        VM.set(std::ptr::from_mut(&mut backing[(id+1)%67]).cast());
        let code=[0,-1,i32::MAX,i32::MIN,65542].get(i).copied().unwrap_or(seed as i32);
        RC.set(code);
        let result=unsafe{original::jni_on_load::<App>(VM.get())};
        let effects=EFFECTS.take();
        assert_eq!(code,result);
        writeln!(output,"{id} {result} {effects:?}").unwrap();
    }
    std::fs::write(concat!(env!("PORT"),"/bridge"),output).unwrap();
}
pub struct Refusal(pub String);
pub trait AudioPull: Send + Sync {
    fn render_interleaved_realtime(&self, out: &mut [f32], rate: u32) -> u32;
}
pub trait MobileAudioStream {
    fn sample_rate_hz(&self) -> u32;
    fn request_start(&mut self) -> Result<(), Refusal>;
    fn request_pause(&mut self) -> Result<(), Refusal>;
    fn request_stop(&mut self) -> Result<(), Refusal>;
    fn is_disconnected(&self) -> bool;
}
thread_local! { static VALUE: std::cell::Cell<[u8;92]>=const {std::cell::Cell::new([0;92])}; }
pub unsafe fn __system_property_get(key: *const i8, dst: *mut i8) {
    assert_eq!(std::ffi::CStr::from_ptr(key),c"ro.build.version.sdk");
    assert_eq!(std::slice::from_raw_parts(dst,92),&[0;92]);
    std::ptr::copy_nonoverlapping(VALUE.get().as_ptr(), dst.cast(), 92);
}
#[allow(dead_code, unused_imports)]
#[path = "reference/lib.rs"]
mod original;
mod k {
    include!(concat!(env!("PORT"), "/native/port.rs"));
}
include!("mock.rs");
fn main() {
    use std::fmt::Write;
    let mut vectors = String::new();
    let mut state = 123u32;
    let cases: &[&[u8]] = &[
        b"",
        b"+",
        b"0",
        b"1",
        b"9",
        b"34",
        b"+28",
        b"29\0garbage",
        b" 23",
        b"-1",
        b"++2",
        b"2+",
        b"4294967295",
        b"4294967296",
        b"4294967289",
        b"4294967300",
        b"12\xff",
        b":",
        b"/",
        b"000041",
        &[48; 92],
    ];
    let output=concat!(env!("PORT"),"/levels");
    #[cfg(candidate)]
    let reference=std::fs::read(output).unwrap();
    let mut levels=Vec::new();
    let mut count=0usize;
    for i in 0..1_000_000 {
        count+=1;
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = [0u8; 92];
        let s = state.to_string();
        let data = cases.get(i).copied().unwrap_or(s.as_bytes());
        b[..data.len()].copy_from_slice(data);
        if i >= cases.len() && state % 3 != 0 {
            b[i % 12] = (state >> 16) as u8;
        }
        if (32..288).contains(&i){b[0]=(i-32) as u8}
        if (288..380).contains(&i){b.fill(48);b[i-288]=0}
        VALUE.set(b);
        let level = original::api_level();
        #[cfg(not(candidate))]
        assert_eq!(k::as_sdk(&b).unwrap(), level, "{i} {b:?}");
        #[cfg(candidate)]
        {
            let at=i*4;
            assert_eq!(u32::from_le_bytes(reference[at..at+4].try_into().unwrap()),level,"{i} {b:?}");
        }
        levels.extend_from_slice(&level.to_le_bytes());
        if i < 32 {
            let bytes = b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>();
            writeln!(
                vectors,
                "pub fn test_sdk_{i}() -> bool:\n\treturn as_sdk(b\"{bytes}\")=={level}"
            )
            .unwrap();
        }
    }
    traces(&mut vectors);
    std::fs::write(env!("VECTORS"), vectors).unwrap();
    #[cfg(not(candidate))]
    std::fs::write(output,&levels).unwrap();
    #[cfg(candidate)]
    assert_eq!(levels.len(),reference.len());
    generated_streams();
    generated_bridge();
    println!("{count}");
}

fn generated_streams(){
    use std::fmt::Write;
    let mut seed=8435u32;
    let mut output=String::new();
    for i in 0..4096{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let stage=[1,2,3,4,6,9,10,11][i%8];
        let code=if i%17==0{0}else{seed as i32};
        STATE.set(Ndk{stage,code,null:seed&0x800!=0,..Ndk::default()});
        let pull=Arc::new(Pull(AtomicU32::new(0)));
        let opened=original::open_aaudio_stream(pull.clone(),Arc::new(||{}));
        write!(output,"{i} {stage} {code} ").unwrap();
        match opened{
            Err(e)=>write!(output,"{}",e.0).unwrap(),
            Ok(mut s)=>{
                write!(output,"{}",s.sample_rate_hz()).unwrap();
                for r in [s.request_start(),s.request_pause(),s.request_stop()]{
                    if let Err(e)=r{write!(output," {}",e.0).unwrap();}
                }
            }
        }
        assert_eq!(Arc::strong_count(&pull),1);
        STATE.with_borrow(|n|writeln!(output," {:?} {:?}",n.log,n.config).unwrap());
    }
    std::fs::write(concat!(env!("PORT"),"/streams"),output).unwrap();
}
