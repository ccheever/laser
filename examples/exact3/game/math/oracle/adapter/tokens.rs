// Capture the Rust macro's input token spelling at the same boundary as stringify!.
macro_rules! shader_fns {
    ($(use $($used:ident)::+;)* $(
        $(#[$meta:meta])* fn $f:ident($($arg:ident: $ty:ident),* $(,)?) -> $ret:ident { $($body:tt)* }
    )*) => {
        fn main() {
            print!("{}",concat!($(stringify!(fn $f($($arg: $ty),*) -> $ret { $($body)* }), "\n",)*));
        }
    };
}
