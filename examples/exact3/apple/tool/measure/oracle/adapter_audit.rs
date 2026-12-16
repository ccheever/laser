// This binary runs in a fresh fixture directory. A counter records only
// successful native returns made in the current entry, never a nested one.
use exact_apple_tool::{build,failure,Failure,Result};
use std::{fs, path::PathBuf, process::Command};
mod ledger;
mod ratchets;
mod launch;
mod measure_ffi {include!("instrumented.rs");}
fn root()->PathBuf{std::env::current_dir().unwrap()}
fn tool_command(program:impl AsRef<std::ffi::OsStr>)->Command{Command::new(program)}
use std::sync::atomic::{AtomicUsize,Ordering::SeqCst};
static CURRENT:AtomicUsize=AtomicUsize::new(0);
static SEEN:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
struct Scope(usize);
impl Drop for Scope{fn drop(&mut self){CURRENT.store(self.0,SeqCst);}}
fn enter(i:usize)->Scope{Scope(CURRENT.swap(i,SeqCst))}
fn witness(){SEEN.fetch_or(1<<CURRENT.load(SeqCst),SeqCst);}
fn product(folder:&str)->build::Product{
    let base=root().join(folder);
    let bundle=base.join("Hello.app");
    fs::create_dir_all(&bundle).unwrap();
    let executable=bundle.join("Hello");
    fs::write(&executable,[0;16]).unwrap();
    fs::write(base.join("link.map"),b"# Object files:\n[ 1] libExactVectors.a(VectorRecord.o)\n# Symbols:\n0x0\t0x10\t[ 1] _vector_decode\n").unwrap();
    build::Product{bundle,executable,identifier:format!("org.example.{folder}"),executable_bytes:16,bundle_bytes:16,ledger:Default::default()}
}
fn main(){
    fs::create_dir_all("apple/swift").unwrap();
    fs::write("apple/ledger.toml","[hello]\nexecutable_bytes=16384\nbundle_bytes=4096\n").unwrap();
    fs::write("pieces.toml","[[piece]]\npath='engine'\n").unwrap();
    launch::audit();
    ratchets::audit();
    println!("{:?}",ledger::rust_crate("__ZN4core3fooE"));
    println!("{:?}",ledger::live_symbols(b"# Symbols:\n# Address\tSize\tFile\tName\n0x0\t0x4\t[ 1] _main\n").unwrap());
    println!("calls {}",SEEN.load(SeqCst));
}
