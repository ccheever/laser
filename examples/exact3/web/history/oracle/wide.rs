// Exercise the real forwarding loop at the first length a K slice cannot hold.
mod history_ffi { include!(env!("BINDINGS")); }
use history_ffi::ffi;
#[derive(Default)]
struct Input {m:Vec<u32>,data:Vec<u8>}
include!("adapter/forward.rs");
include!(env!("REFERENCE"));
fn main(){
    let limit=1usize<<32;
    let marker="verdict='Accepted';";
    let mut source=" ".repeat(limit);
    source.push_str(marker);
    let n=source.len();
    let expected=wire_commit(true,source.clone());
    assert!(expected.ends_with("verdict='Accepted';persistSave();"));
    eprintln!("Rust {n} -> {}", expected.len());
    let got=Input{m:vec![1],data:source.into_bytes()}.string(ffi::web_persist_commit,"persist_commit");
    assert!(got==expected,"commit output mismatch at {n} bytes");
    println!("{{\"bytes\":{n},\"output\":{}}}",got.len());
}
