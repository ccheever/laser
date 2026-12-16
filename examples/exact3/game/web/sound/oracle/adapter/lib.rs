pub use exact_game_sound::Sound;
use exact_game_web::Session;
mod bindings {include!(env!("TINY_ABI"));}
pub use bindings::ffi as k;

pub fn take_from(sound:&mut Sound,session:&mut Session)->u32 {
    let mut reader = None;
    let mut status=0;
    for step in 0.. {
        match k::gwn_take(step,status).unwrap() {
            3=>reader=Some(sound.reader().clone()),
            4=>status=session.take(&reader.take().unwrap(),&mut |w,u|sound.take(w,u)),
            code=>return code
        }
    }
    unreachable!()
}
pub fn rollback(session:&mut Session,op:u32)->u32 {
    match op {
        1=>session.hold(),
        2=>session.rewind(),
        3=>session.confirm(),
        _=>unreachable!()
    }
}
#[macro_export]
macro_rules! sound_calls {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $out:ty = $body:expr;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name($($arg: $ty),*) -> $out { $body }
    )*};
}
#[macro_export]
macro_rules! export {
    ($sounds:expr) => {
        use exact_game_web::Session as WebShell;
        use $crate::Sound as WebSound;
        $crate::sound_calls! {
            sound_new(s:&mut WebShell) -> *mut WebSound = {
                if $crate::k::gwn_admit(s.world().is_some()).unwrap() {
                    Box::into_raw(Box::new(WebSound::new(&$sounds,s.reader())))
                } else {std::ptr::null_mut()}
            };
            sound_sounds(x:&mut WebSound) -> () = x.sounds();
            sound_open(x:&mut WebSound,rate:u32) -> () = x.open(rate);
            sound_close(x:&mut WebSound) -> () = x.close();
            sound_take(x:&mut WebSound,s:&mut WebShell) -> u32 = $crate::take_from(x,s);
            sound_output(x:&WebSound) -> *const u8 = x.output.as_ptr();
            sound_output_len(x:&WebSound) -> u32 = $crate::k::gwn_abi_len(x.output.len() as u64).unwrap();
            sound_count(x:&WebSound,i:u32) -> u64 = $crate::k::gwn_count(&x.counts,i).unwrap();
            sound_keys(x:&mut WebSound) -> *const u64 = x.ledger.words().as_ptr();
            sound_keys_len(x:&WebSound) -> u32 = u32::try_from($crate::k::gwn_ledger(x.ledger.keys().len() as u64,env!("TINY_OVERFLOW")=="yes").unwrap()).expect("attempt to multiply with overflow");
        }
    };
}
#[macro_export]
macro_rules! rollback {
    () => {
        $crate::sound_calls! {
            sound_hold(s:&mut exact_game_web::Session) -> u32 = $crate::rollback(s,$crate::k::gwn_hold().unwrap());
            sound_rewind(s:&mut exact_game_web::Session) -> u32 = $crate::rollback(s,$crate::k::gwn_rewind().unwrap());
            sound_confirm(s:&mut exact_game_web::Session) -> u32 = $crate::rollback(s,$crate::k::gwn_confirm().unwrap());
        }
    };
}
