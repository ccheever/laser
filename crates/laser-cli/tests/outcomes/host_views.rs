//! @ref LLP 0043.037.001#extent — exercise both sides of the
//! generated ABI. The native client never constructs a raw descriptor.
use super::{LASER, Trial};
use std::fs;

const SOURCE: &str = r#"extern fn bytes(x: Slice[u8]) -> u64
extern fn words(a,b: Slice[u32], n: u64) -> u64

record Block:
  data: FixedArray[u32,3]
fn read(x: Slice[u8]) -> u64:
  return bytes(x)
pub fn start(x: Slice[u8], skip: u32) -> u64:
  return read(x.tail(skip))
pub fn mixed(x: Slice[u8], data: Slice[u32]) -> u64:
  return words(a: data, b: data.tail(1), n: bytes(x))
pub fn both(a,b: Slice[u8]) -> u64:
  let n=bytes(a)
  return n+%bytes(b)
pub fn local() -> u64:
  var buf: FixedArray[u32,3]=fixed_new()
  buf[1]=99
  return words(a: buf.as_slice(), b: buf.as_slice().tail(1), n: bytes(b"k"))
pub fn fresh() -> u64:
  var buf: Arena[u8]=arena_new(0)
  return bytes(buf.as_slice())
pub fn field() -> u64:
  var block=Block(data: fixed_new())
  block.data[1]=8
  let n=words(a: block.data.as_slice(), b: block.data.as_slice().tail(1), n: 0)
  block.data[1]=11
  return n+as_u64(block.data[1])
pub fn filled(value: u8) -> u64:
  var buf: Arena[u8]=arena_new(0)
  if not buf.fill(2048,value): return 0
  return both(a: buf.as_slice(), b: buf.as_slice().tail(1))
"#;

const BUILD: &[&str] = &[
    "build",
    "views.lsrk",
    "--release",
    "--host",
    "--emit-abi",
    ".",
    "--static-lib",
    "libviews.a",
    "--json",
];

#[test]
fn host_views_target_and_loan_rules() {
    let t = Trial::new("views-check");
    t.write("views.lsrk", SOURCE);
    let pretty = t.run(
        LASER,
        &["fmt", "views.lsrk", "--readable", "--stdout"],
        true,
    );
    t.write("pretty.lsrk", &pretty);
    let log = t.run(LASER, &["check", "pretty.lsrk", "--json"], true);
    for s in [
        r#""version":2"#,
        "laserk_host_v2_",
        "Slice[u8]",
        "Slice[u32]",
    ] {
        assert!(log.contains(s), "{log}");
    }
    for cmd in ["test", "verify"] {
        t.run(LASER, &[cmd, "views.lsrk"], false);
    }
    for (a, b) in [
        ("bytes(x:", "bytes(edit x:"),
        ("start(x:", "start(edit x:"),
        ("Slice[u8]", "Slice[i32]"),
        ("Slice[u32]", "Slice[bool]"),
        ("Slice[u8]", "Slice[Slice[u8]]"),
        ("-> u64", "-> Slice[u8]"),
        ("return read(", "facets fuel\n  return read("),
        ("return read(", "facets no_gc\n  return read("),
        ("return read(", "certify no_alloc\n  return read("),
        ("b: data.tail(1)", "b: x"),
    ] {
        assert!(SOURCE.contains(a));
        t.write("bad.lsrk", &SOURCE.replace(a, b));
        let log = t.run(LASER, &["check", "bad.lsrk"], false);
        if b.starts_with("facets") {
            assert!(log.contains("cannot promise no_gc or fuel"), "{log}");
        }
        if b.starts_with("certify") {
            assert!(log.contains("host builds exclude certify"), "{log}");
        }
        if b.contains("edit") {
            assert!(log.contains("read-only"), "{log}");
        }
    }
    t.write(
        "conflict.lsrk",
        r#"extern fn words(a: Slice[u32], n: u32) -> u32
fn change(edit x: Slice[u32]) -> u32:
  x[0]=7
  return 1
pub fn read() -> u32:
  var buf: FixedArray[u32,3]=fixed_new()
  return words(a: buf.as_slice(), n: change(edit x: buf.as_mut_slice()))
"#,
    );
    assert!(
        t.run(LASER, &["check", "conflict.lsrk"], false)
            .contains("LSR1003")
    );
    for edit in ["let moved=buf", "let grew=buf.push(5)"] {
        t.write(
            "locked.lsrk",
            &format!(
                r#"extern fn read(x: Slice[u8]) -> u64
pub fn f() -> u64:
  var buf:Arena[u8]=arena_new(0)
  if not buf.fill(2048,37): return 0
  let x=buf.as_slice().tail(1)
  {edit}
  return read(x)
"#
            ),
        );
        assert!(
            t.run(LASER, &["check", "locked.lsrk"], false)
                .contains("LSR1003")
        );
    }
    t.write("result.lsrk", "extern fn tick() -> u32\npub fn bad(x: Slice[u8]) -> Slice[u8]:\n  let n=tick()\n  return x\n");
    t.run(LASER, &["check", "result.lsrk"], false);
    t.write("old.wasm", "last build");
    for src in [
        "extern fn consume(x: Slice[u8]) -> u32\npub fn call() -> u32:\n  return consume(b\"k\")\n",
        "extern fn tick() -> u32\npub fn call(x: Slice[u32]) -> u32:\n  return tick()\n",
    ] {
        t.write("limited.lsrk", src);
        t.run(LASER, &["check", "limited.lsrk"], true);
        for args in [
            &["check", "limited.lsrk", "--target=wasm32"][..],
            &[
                "build",
                "limited.lsrk",
                "--target=wasm32",
                "--host",
                "-o",
                "old.wasm",
            ],
        ] {
            assert!(
                t.run(LASER, args, false)
                    .contains("borrowed host inputs require a native target")
            );
            assert_eq!(fs::read(t.0.join("old.wasm")).unwrap(), b"last build");
        }
    }
}

#[test]
fn host_views_lend_only_until_return() {
    let t = Trial::new("views-native");
    t.write("views.lsrk", SOURCE);
    t.run(LASER, BUILD, true);
    check_layout(&t);
    t.write("main.rs",r#"mod views;
use views::host::{Host,Error,start,mixed,local,both,fresh,filled,field};
#[derive(Default)]
struct H{count:usize,mode:u8,first:usize}
impl Host for H{
 type Error=u8;
 fn bytes(&mut self,x:&[u8])->Result<u64,u8>{
  self.count+=1;
  if !x.is_empty(){self.first=x.as_ptr() as usize;}
  match self.mode{
    1=>Err(88),
    2=>panic!("stop"),
    4=>{
      assert_eq!(x[0],37);
      let mut child=H{mode:5,..H::default()};
      assert_eq!(filled(&mut child,72),Ok(4095));
      let inner=child.first-1;
      assert!(inner+2048<=self.first || self.first+x.len()<=inner);
      assert!(x.iter().all(|b|*b==37));
      Ok(x.len() as u64)
    }
    5=>{assert!(x.iter().all(|b|*b==72));Ok(x.len() as u64)}
    3=>{self.mode=0;assert_eq!(start(self,x,0),Ok(x.len() as u64));Ok(x.len() as u64)},
    _=>Ok(x.len() as u64)
  }
 }
 fn words(&mut self,a:&[u32],b:&[u32],n:u64)->Result<u64,u8>{
  self.count+=1;
  assert_eq!(a[1..].as_ptr(),b.as_ptr());
  assert_eq!(&a[1..],b);
  Ok(u64::from(b[0])+n)
 }
}
fn main(){
 let mut h=H::default();
 let input=b"abcdef";
 assert_eq!(start(&mut h,input,2),Ok(4));
 assert_eq!(h.first,input[2..].as_ptr() as usize);
 assert_eq!(start(&mut h,input,6),Ok(0));
 assert_eq!(fresh(&mut h),Ok(0));
 assert_eq!(local(&mut h),Ok(100));
 assert_eq!(mixed(&mut h,input,&[0,u32::MAX]),Ok(u64::from(u32::MAX)+6));
 assert_eq!(both(&mut h,input,&input[2..]),Ok(10));
 h.count=0;
 assert_eq!(mixed(&mut h,input,&[]),Err(Error::Trap(1)));
 assert_eq!(start(&mut h,input,7),Err(Error::Trap(1)));
 assert_eq!(h.count,0);
 h.mode=1;
 assert_eq!(both(&mut h,input,input),Err(Error::Host(88)));
 assert_eq!(h.count,1);
 h.mode=2;
 assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||both(&mut h,input,input))).is_err());
 assert_eq!(h.count,2);
 h.mode=3;
 assert_eq!(start(&mut h,input,1),Ok(5));
 assert_eq!(h.count,4);
 h.mode=4;
 assert_eq!(filled(&mut h,37),Ok(4095));
 assert_eq!(field(&mut h),Ok(19));
 std::thread::scope(|s|{for _ in 0..4{s.spawn(||assert_eq!(local(&mut H::default()),Ok(100)));}});
}
"#);
    let compile = [
        "--edition=2024",
        "-Dwarnings",
        "main.rs",
        "-Lnative=.",
        "-lstatic=views",
    ];
    t.run("rustc", &compile, true);
    t.run("./main", &[], true);
    let old = fs::read(t.0.join("views.rs")).unwrap();
    t.write(
        "views.lsrk",
        &SOURCE
            .replace(
                "return both(a: buf.as_slice(), b: buf.as_slice().tail(1))",
                "return bytes(buf.as_slice())",
            )
            .replace("both(a,b: Slice[u8])", "both(a,b: Slice[u32])")
            .replace(
                "let n=bytes(a)\n  return n+%bytes(b)",
                "return words(a: a, b: b, n: 0)",
            ),
    );
    t.run(LASER, BUILD, true);
    fs::write(t.0.join("views.rs"), old).unwrap();
    assert!(t.run("rustc", &compile, false).contains("laserk_host_v2_"));
}

#[test]
fn host_views_forbid_escape() {
    let t = Trial::new("views-escape");
    t.write("views.lsrk","extern fn use_bytes(x: Slice[u8]) -> u32\npub fn run() -> u32:\n  return use_bytes(b\"hi\")\n");
    t.run(LASER, BUILD, true);
    for (attempt, reason) in [
        ("self.0=x; Ok(1)", "lifetime"),
        ("Err(x)", "lifetime"),
        ("x[0]=42; Ok(1)", "cannot assign"),
    ] {
        t.write(
            "bad.rs",
            &format!(
                r#"mod views;
struct Store<'a>(&'a [u8]);
impl<'a> views::host::Host for Store<'a>{{
 type Error=&'a [u8];
 fn use_bytes(&mut self,x:&[u8])->Result<u32,Self::Error>{{ {attempt} }}
}}"#
            ),
        );
        let log = t.run(
            "rustc",
            &["--edition=2024", "--crate-type=lib", "bad.rs"],
            false,
        );
        assert!(log.contains(reason), "{log}");
    }
}

fn check_layout(t: &Trial) {
    t.write("layout.c",r#"#include "views.c"
#include <stddef.h>
#define CHECK(T) _Static_assert(sizeof(((T*)0)->len)==4 && offsetof(T,ptr)==0 && offsetof(T,len)==sizeof(void*) && sizeof(T)==2*sizeof(void*) && _Alignof(T)==_Alignof(void*), "layout")
CHECK(LaserSliceU8);
CHECK(LaserSliceU32);
"#);
    t.run("cc", &["-std=c11", "-fsyntax-only", "layout.c"], true);
    let wire = fs::read_to_string(t.0.join("views.rs")).unwrap();
    assert!(wire.contains("pub mod host {"));
    t.write(
        "layout.rs",
        &wire.replace(
            "pub mod host {",
            r#"pub mod host {
pub fn check_descriptors(){
    #[cfg(target_pointer_width="64")]
    {
        // Test the very same length conversion without allocating 4 GiB.
        // Zero-sized elements are only used here, never on the wire.
        let huge=&[();u32::MAX as usize+1];
        assert!(View::new(huge).is_none());
        assert_eq!(View::new(&huge[1..]).unwrap().len,u32::MAX);
    }
    struct Reject(u32);
    impl Host for Reject {
        type Error=();
        fn bytes(&mut self,_:&[u8])->Result<u64,()>{self.0+=1;Ok(0)}
        fn words(&mut self,_:&[u32],_:&[u32],_:u64)->Result<u64,()>{self.0+=1;Ok(0)}
    }
    let mut h=Reject(0);
    let frame=Frame::new(&mut h);
    let p=(&frame as *const Frame<'_,Reject>).cast();
    let mut out=42;
    let storage=[0u32;2];
    let bad=storage.as_ptr().cast::<u8>().wrapping_add(1).cast::<u32>();
    // Only exercise paths that reject a malformed descriptor before use.
    unsafe {
        assert_eq!(__k_hook0::<Reject>(p,View{ptr:std::ptr::null(),len:1},&mut out),2);
        assert_eq!(__k_hook1::<Reject>(p,View::new(&storage).unwrap(),View{ptr:bad,len:1},0,&mut out),2);
        #[cfg(target_pointer_width="32")]
        assert_eq!(__k_hook1::<Reject>(p,View::new(&storage).unwrap(),View{ptr:storage.as_ptr(),len:u32::MAX},0,&mut out),2);
    }
    drop(frame);
    assert_eq!((out,h.0),(42,0));
}
const _: () = {
    use std::mem::{offset_of,size_of,align_of};
    assert!(offset_of!(View<u8>,ptr)==0 && offset_of!(View<u32>,ptr)==0);
    assert!(offset_of!(View<u8>,len)==size_of::<usize>());
    assert!(offset_of!(View<u32>,len)==size_of::<usize>());
    assert!(size_of::<View<u8>>()==2*size_of::<usize>());
    assert!(size_of::<View<u32>>()==2*size_of::<usize>());
    assert!(align_of::<View<u8>>()==align_of::<usize>());
    assert!(align_of::<View<u32>>()==align_of::<usize>());
};
"#,
        ),
    );
    t.write(
        "probe.rs",
        "mod layout; fn main(){layout::host::check_descriptors()}",
    );
    t.run(
        "rustc",
        &["--edition=2024", "probe.rs", "-Lnative=.", "-lstatic=views"],
        true,
    );
    t.run("./probe", &[], true);
}
