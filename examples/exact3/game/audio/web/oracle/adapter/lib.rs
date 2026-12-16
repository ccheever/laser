pub use exact_game_audio_player::Player;
mod bindings {include!(env!("TINY_ABI"));}
pub use bindings::ffi as k;
#[macro_export]
macro_rules! exports {
    (open) => { $crate::exports!(@bank gaw_mixer); };
    (open_plain) => { $crate::exports!(@bank gaw_plain); };
    (@bank $choice:ident) => {
        use $crate::k;
        $crate::exports! {
            player_new(rate:u32,hz:u32,delay:u32,held:u32) -> *mut $crate::Player =
                Box::into_raw(Box::new($crate::Player::new(rate,hz,delay,k::gaw_held(held).unwrap())));
            player_input(p:&mut $crate::Player,len:u32) -> *mut u8 = {
                let old=p.input.len() as u32;
                p.input.resize(len as usize,0xa5);
                k::gaw_resize(old,&mut p.input).unwrap();
                p.input.as_mut_ptr()
            };
            player_open(p:&mut $crate::Player) -> u32 = {
                match k::$choice().unwrap() {
                    1 => p.open(),
                    2 => p.open_plain(),
                    _ => unreachable!(),
                }
            };
            player_push(p:&mut $crate::Player,arrived:u64) -> u32 = p.push(arrived);
            player_pause(p:&mut $crate::Player,bits:u32) -> () = p.paused=k::gaw_pause(bits).unwrap();
            player_volume(p:&mut $crate::Player,level:u16) -> u32 =
                k::gaw_volume(p.set_master_volume(level).is_err()).unwrap();
            player_clock(p:&mut $crate::Player,held:u32) -> () = p.held=k::gaw_held(held).unwrap();
            player_render(p:&mut $crate::Player,frames:u32) -> *const f32 = {
                p.render(frames as usize);
                p.output.as_ptr()
            };
            player_count(p:&$crate::Player,which:u32) -> u64 = k::gaw_count(&p.all(),which).unwrap();
            player_keys(p:&mut $crate::Player) -> *const u64 = p.ledger.words().as_ptr();
            player_keys_len(p:&$crate::Player) -> u32 = u32::try_from(k::gaw_ledger(p.ledger.keys().len() as u64,env!("TINY_OVERFLOW")=="yes").unwrap()).expect("attempt to multiply with overflow");
            player_message(p:&$crate::Player) -> *const u8 = p.receipt.bytes.as_ptr();
            player_message_len(p:&$crate::Player) -> u32 = k::gaw_abi_len(p.receipt.bytes.len() as u64).unwrap();
        }
    };
    ($($name:ident($($arg:ident: $ty:ty),*) -> $out:ty = $body:expr;)*) => {$(
        #[no_mangle]
        #[allow(unsafe_code)]
        pub extern "C" fn $name($($arg: $ty),*) -> $out { $body }
    )*};
}
