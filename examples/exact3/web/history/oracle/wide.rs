// Exercise the real forwarding loops at the first length a K slice
// cannot hold. Each Rust answer is computed by the original body.
mod history_ffi { include!(env!("BINDINGS")); }
use history_ffi::ffi;
#[derive(Default)]
struct Input {m:Vec<u32>,data:Vec<u8>}
include!("adapter/forward.rs");
include!(env!("REFERENCE"));
include!(env!("TOKEN"));
use active::events::replace_once;
mod kept {include!(env!("WIRE"));}
mod active {pub mod events {include!(env!("EVENT"));}}
fn spaces(limit:usize,tail:&str)->String{
    let mut s=String::with_capacity(limit+tail.len()+256);
    s.extend(std::iter::repeat(' ').take(limit));
    s.push_str(tail);
    s
}
fn main(){
    let limit=1usize<<32;
    let marker="verdict='Accepted';";
    let source=spaces(limit,marker);
    let n=source.len();
    let expected=wire_commit(true,source.clone());
    assert!(expected.ends_with("verdict='Accepted';persistSave();"));
    eprintln!("Rust {n} -> {}", expected.len());
    let got=Input{m:vec![1],data:source.into_bytes()}.string(ffi::web_persist_commit,"persist_commit");
    assert!(got==expected,"commit output mismatch at {n} bytes");
    let commit=got.len();
    drop((got,expected));
    // A token at the end of the source, one inside a quoted span and one
    // straddling no part boundary: only the forwarding loop changes.
    let source=spaces(limit,"ab(ab)'ab'xab");
    let expected=code_replace(&source,"ab","cd");
    assert!(expected.ends_with("cd(cd)'ab'xab"));
    let got=Input::replace_parts(&source,"ab","cd",true,1<<23);
    assert!(got==expected,"code_replace mismatch at {} bytes",source.len());
    let token=got.len();
    drop((got,expected,source));
    // An empty needle: Rust copies a source quoted throughout.
    let mut source=String::with_capacity(limit+2);
    source.push('`');
    source.extend(std::iter::repeat(' ').take(limit));
    source.push('`');
    let expected=code_replace(&source,"","x");
    assert!(expected==source);
    let got=Input::replace_parts(&source,"","x",true,1<<23);
    assert!(got==expected,"empty-needle code_replace mismatch at {} bytes",source.len());
    let quoted=got.len();
    drop((got,expected,source));
    let hook="patch(r,prepared);";
    let tail=spaces(limit,"patch(r,prepared);settled()");
    let expected=kept::wire(tail.clone(),hook,true).unwrap();
    let got=Input::hook_parts(tail,hook,true,1<<23).unwrap();
    assert!(got==expected,"kept wire mismatch");
    let wire=got.len();
    drop((got,expected));
    let tail=spaces(limit,"patch(r,prepared);patch(r,prepared);");
    let expected=kept::wire(tail.clone(),hook,false).unwrap_err();
    assert_eq!(Input::hook_parts(tail,hook,false,1<<23).unwrap_err(),expected);
    println!("{{\"bytes\":{n},\"output\":{commit},\"code_replace\":{token},\"kept_wire\":{wire},\"kept_wire_refused\":{},\"empty_needle_quoted\":{quoted}}}",expected.len());
}
