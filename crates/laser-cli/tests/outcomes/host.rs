//! @ref LLP 0043.034.000#routes-and-tests — compile and execute
//! real paired clients, including stale and failing operations.
use super::{LASER, Trial};
use std::fs;

const PROGRAM: &str = r#"extern fn vote(n: u32) -> bool
extern fn tick(n: u64) -> u32
extern fn put(left,right: u32) -> i32
extern fn byte(n: u8) -> u8

fn consult(n: u32) -> bool:
  return vote(n)
pub fn choose(second: bool) -> bool:
  return consult(1) and (not second or consult(2))
pub fn order(d: u32, n: u64) -> i32:
  return put(left: tick(1)/d, right: tick(n))
pub fn narrow(n: u8) -> u8:
  return byte(n)
pub fn catch_unwind() -> bool:
  facets no_gc, fuel
  return true
pub fn before(d: u32,n: u64) -> i32:
  return put(left: 1/d, right: tick(n))
pub fn unsigned(n: u64) -> u32:
  return tick(n)
pub fn signed(n: u32) -> i32:
  return put(left: n, right: 0)
pub fn held() -> bool:
  var rows: Arena[u32]=arena_new(0)
  for i in 0..<8192:
    if not rows.push(i): return false
  return vote(rows.len)
"#;

#[test]
fn host_closed_world_and_effects() {
    let t = Trial::new("host-check");
    t.write("17-ops.lsrk", PROGRAM);
    t.run(LASER, &["check", "17-ops.lsrk", "--json"], true);
    let pretty = t.run(
        LASER,
        &["fmt", "17-ops.lsrk", "--readable", "--stdout"],
        true,
    );
    t.write("pretty.lsrk", &pretty);
    t.run(LASER, &["check", "pretty.lsrk"], true);
    for cmd in ["lower-k", "test", "verify"] {
        t.run(LASER, &[cmd, "17-ops.lsrk"], false);
    }
    t.run(LASER, &["build", "17-ops.lsrk", "--emit-abi", "."], false);
    for (from, to) in [
        ("vote(n)", "missing(n)"),
        ("vote(n)", "vote()"),
        ("vote(n)", "vote(true)"),
        ("vote(n)", "vote(edit n: n)"),
        ("return byte(n)", "return n"),
        (
            "extern fn vote",
            "extern fn vote(n:u32) -> bool\nextern fn vote",
        ),
        ("extern fn vote(n: u32)", "extern fn vote(n: Slice[u8])"),
        ("extern fn vote(n: u32)", "extern fn vote(edit n: u32)"),
        ("left,right", "left,left"),
        ("left: tick(1)/d", "wrong: tick(1)/d"),
        ("pub fn narrow(n: u8)", "pub fn narrow(edit n: u8)"),
        ("return consult(1)", "facets no_gc\n  return consult(1)"),
        ("return consult(1)", "facets fuel\n  return consult(1)"),
        ("return consult(1)", "certify no_alloc\n  return consult(1)"),
        ("return consult(1)", "certify no_trap\n  return consult(1)"),
        ("return vote(n)", "let vote=n\n  return vote(n)"),
        ("return vote(n)", "requires vote(n)\n  return vote(n)"),
        ("vote", "popcnt32"),
        ("catch_unwind", "__k_hook0"),
        ("return vote(n)", "ensures result==true\n  return vote(n)"),
    ] {
        assert!(PROGRAM.contains(from));
        t.write("bad.lsrk", &PROGRAM.replace(from, to));
        t.run(LASER, &["check", "bad.lsrk"], false);
    }
}

#[test]
fn host_native_preserves_order_failure_and_borrows() {
    let t = Trial::new("host-native");
    let program = format!(
        "{PROGRAM}\npub fn Some() -> bool:\n  return true\npub fn None() -> bool:\n  return true\n"
    );
    t.write("driver.lsrk", &program);
    let build = [
        "build",
        "driver.lsrk",
        "--host",
        "--release",
        "--emit-abi",
        ".",
        "--static-lib",
        "libdriver.a",
        "--json",
    ];
    let log = t.run(LASER, &build, true);
    assert!(log.contains("\"verification_mode\":\"runtime\""), "{log}");
    let client = r#"mod driver;
use driver::host::{Host,Error,choose,held,order,narrow,before};
struct Provider<'a>{ log:&'a mut Vec<u64>, mode:u32 }
impl Host for Provider<'_>{
    type Error=String;
    fn vote(&mut self,n:u32)->Result<bool,String>{
        self.log.push(n as u64);
        match self.mode{
            1=>Ok(false),
            2=>Err(format!("stopped at {n}")),
            3=>panic!("vote failed"),
            4=>{self.mode=0;choose(self,false).map_err(|_|"inner".to_string())},
            _=>Ok(true)
        }
    }
    fn tick(&mut self,n:u64)->Result<u32,String>{
        self.log.push(n);if self.mode==2 {Err("stop".into())}else{Ok(n as u32)}
    }
    fn put(&mut self,left:u32,right:u32)->Result<i32,String>{
        self.log.push(3);Ok((left as i32).wrapping_sub(right as i32))
    }
    fn byte(&mut self,n:u8)->Result<u8,String>{Ok(n)}
}
struct Other;
impl Host for Other {
    type Error=&'static str;
    fn vote(&mut self,_:u32)->Result<bool,Self::Error>{Err("other")}
    fn tick(&mut self,_:u64)->Result<u32,Self::Error>{Ok(0)}
    fn put(&mut self,_:u32,_:u32)->Result<i32,Self::Error>{Ok(0)}
    fn byte(&mut self,n:u8)->Result<u8,Self::Error>{Ok(!n)}
}
fn main(){
 let mut v=vec![];
 let mut h=Provider{log:&mut v,mode:0};
 for (mode,second,result,trace) in [(0,false,true,&[1][..]),(0,true,true,&[1,2]),(1,true,false,&[1]),(4,true,true,&[1,1,2])]{
    h.mode=mode;h.log.clear();assert_eq!(choose(&mut h,second),Ok(result));assert_eq!(h.log,trace)
 }
 h.log.clear();h.mode=2;
 assert_eq!(choose(&mut h,true),Err(Error::Host("stopped at 1".to_owned())));
 assert_eq!(order(&mut h,0,4),Err(Error::Host("stop".to_owned())));assert_eq!(*h.log,[1,1]);
 assert_eq!(held(&mut h),Err(Error::Host("stopped at 8192".to_owned())));
 h.mode=0;h.log.clear();
 assert!(matches!(before(&mut h,0,9),Err(Error::Trap(_))));assert!(h.log.is_empty());
 assert!(matches!(order(&mut h,0,9),Err(Error::Trap(_))));assert_eq!(*h.log,[1]);
 let n=(1u64<<63)+42;
 assert_eq!(order(&mut h,1,n),Ok(-41));assert_eq!(*h.log,[1,1,n,3]);
 h.mode=3;
 let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||choose(&mut h,true))).unwrap_err();
 assert_eq!(panic.downcast_ref::<&str>(),Some(&"vote failed"));
 assert_eq!(narrow(&mut h,255),Ok(255));
 assert_eq!(narrow(&mut Other,255),Ok(0));
 assert_eq!(choose(&mut Other,true),Err(Error::Host("other")));
 assert_eq!(narrow(&mut h,255),Ok(255));
}"#;
    t.write("main.rs", client);
    let rust = [
        "--edition=2024",
        "-Dwarnings",
        "main.rs",
        "-Lnative=.",
        "-lstatic=driver",
        "-O",
    ];
    t.run("rustc", &rust, true);
    t.run("./main", &[], true);
    let old = fs::read(t.0.join("driver.rs")).unwrap();
    t.write(
        "driver.lsrk",
        &program
            .replace("left,right", "right,left")
            .replace("put(left:", "put(right:")
            .replace(", right:", ", left:"),
    );
    t.run(LASER, &build, true);
    let new = fs::read(t.0.join("driver.rs")).unwrap();
    assert_ne!(old, new);
    // A failure publishing the last output restores both earlier ones.
    let c = fs::read(t.0.join("driver.c")).unwrap();
    fs::create_dir(t.0.join("blocked.a")).unwrap();
    let mut blocked = build;
    blocked[7] = "blocked.a";
    assert_eq!(build[7], "libdriver.a");
    t.write("driver.lsrk", &program);
    t.run(LASER, &blocked, false);
    assert_eq!(fs::read(t.0.join("driver.c")).unwrap(), c);
    assert_eq!(fs::read(t.0.join("driver.rs")).unwrap(), new);
    fs::write(t.0.join("driver.rs"), old).unwrap();
    let log = t.run("rustc", &rust, false);
    assert!(log.contains("laserk_host_v1_"), "{log}");
}

#[test]
fn host_native_wide_return_is_never_truncated_by_wasm() {
    let t = Trial::new("host-wide");
    t.write(
        "wide.lsrk",
        "extern fn first() -> u64\npub fn get() -> u64:\n  return first()\n",
    );
    t.run(LASER, &["check", "wide.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "wide.lsrk",
            "--host",
            "--emit-abi",
            ".",
            "--static-lib",
            "libwide.a",
        ],
        true,
    );
    t.write(
        "main.rs",
        r#"mod wide;
use wide::host::*;
struct One;
impl Host for One{type Error=();fn first(&mut self)->Result<u64,()>{Ok(u64::MAX)}}
fn main(){assert_eq!(get(&mut One),Ok(u64::MAX));}
"#,
    );
    t.run(
        "rustc",
        &["--edition=2024", "main.rs", "-Lnative=.", "-lstatic=wide"],
        true,
    );
    t.run("./main", &[], true);
    for args in [
        &["check", "wide.lsrk", "--target=wasm32"][..],
        &[
            "build",
            "wide.lsrk",
            "--target=wasm32",
            "--host",
            "-o",
            "wide.wasm",
        ],
    ] {
        assert!(t.run(LASER, args, false).contains("32 bits"));
    }
}

#[test]
fn host_wasm_checks_replies_and_reentry_and_stale_bindings() {
    let t = Trial::new("host-web");
    t.write("driver.lsrk", PROGRAM);
    let build = [
        "build",
        "driver.lsrk",
        "--host",
        "--release",
        "--target=wasm32",
        "-o",
        "unit.wasm",
    ];
    t.run(LASER, &build, true);
    let old = fs::read(t.0.join("unit.wasm")).unwrap();
    for more in [
        &["--emit-abi", "."][..],
        &["--host"],
        &["--lean"],
        &["--out", "else.wasm"],
        &["--wasm-export", "hidden"],
        &["--wasm-ld-arg=--export-all"],
        &["--owner", "Queue"],
    ] {
        t.run(LASER, &[&build[..], more].concat(), false);
    }
    t.write("driver.lsrk", &format!("// comment\n{PROGRAM}"));
    t.run(LASER, &build, true);
    assert_eq!(fs::read(t.0.join("unit.wasm")).unwrap(), old);
    t.write("driver.lsrk", &PROGRAM.replace("vote(n)", "missing()"));
    t.run(LASER, &build, false);
    assert_eq!(fs::read(t.0.join("unit.wasm")).unwrap(), old);
    t.write(
        "driver.lsrk",
        &PROGRAM
            .replace("left,right", "right,left")
            .replace("put(left:", "put(right:")
            .replace(", right:", ", left:"),
    );
    t.run(LASER, &build, true);
    fs::write(t.0.join("first.wasm"), old).unwrap();
    t.write("run.cjs",r#"const a=require('node:assert/strict')
const mod=p=>new WebAssembly.Module(require('fs').readFileSync(p+'.wasm'))
const m=mod('first')
const sections=WebAssembly.Module.customSections(m,'laser.host')
a.equal(sections.length,1)
const meta=JSON.parse(Buffer.from(sections[0]))
a.equal(meta.version,1)
a.equal(meta.module,'driver')
a.deepEqual(meta.imports[2],{name:'put',args:[{name:'left',type:'u32'},{name:'right',type:'u32'}],result:'i32',reply:'tag32'})
const p=meta.prefix
a.deepEqual(WebAssembly.Module.imports(m).map(i=>i.name).sort(),['byte','put','tick','vote'])
a(WebAssembly.Module.imports(m).every(i=>i.module===p && i.kind==='function'))
a.deepEqual(WebAssembly.Module.exports(m).map(i=>i.name).sort(),[p+'choose',p+'order',p+'narrow',p+'catch_unwind',p+'held',p+'before',p+'unsigned',p+'signed','memory'].sort())
a.equal(meta.imports[0].reply,'tag8')
let log=[],reply=65537,attempt=false,override=null
const tag=1n<<48n
const status=n=>n*256
const host={
  vote(n){log.push(n);if(attempt){
    a.equal(choose(0),status(4));a.equal(choose(2),status(4))
  }return reply},
  tick(n){log.push(BigInt.asUintN(64,n));return override??(tag+BigInt.asUintN(32,n))},
  put(a,b){log.push(3);return override??(tag+BigInt((a-b)>>>0))},
  byte(n){return reply}
}
a.throws(()=>new WebAssembly.Instance(m,{[p]:{...host,byte:undefined}}))
a.throws(()=>new WebAssembly.Instance(mod('unit'),{[p]:host}))
const e=new WebAssembly.Instance(m,{[p]:host}).exports
const choose=e[p+'choose'],order=e[p+'order'],byte=e[p+'narrow']
a.equal(choose(2),status(3));a.equal(byte(256),status(3));a.deepEqual(log,[])
attempt=true;a.equal(choose(1),65537);a.deepEqual(log,[1,2]);attempt=false
log=[];reply=65536;a.equal(choose(1),65536);a.deepEqual(log,[1])
for(const r of [undefined,0,1,2,256,511,513,768,1024,-1,2**32+1,65538,65536+256]){
 log=[];reply=r;a.equal(choose(1),status(3));a.deepEqual(log,[1])
}
reply=65536+256;a.equal(byte(255),status(3));reply=65536+255;a.equal(byte(255),65536+255)
reply=status(2);log=[];a.equal(choose(1),status(2));a.deepEqual(log,[1])
a.equal(e[p+'held'](),status(2))
const high=e.memory.buffer.byteLength
for(let i=0;i<16;i++)a.equal(e[p+'held'](),status(2))
a.equal(e.memory.buffer.byteLength,high)
log=[];a.equal(e[p+'before'](0,9n),1n<<32n);a.deepEqual(log,[])
a.equal(order(0,9n),1n<<32n);a.deepEqual(log,[1n])
const wide=(1n<<63n)+42n
log=[];a.equal(order(1,wide),tag+BigInt.asUintN(32,-41n));a.deepEqual(log,[1n,wide,3])
const u=e[p+'unsigned'],i=e[p+'signed']
for(const x of [0n,1n,0x7fff_ffffn,0x8000_0000n,0xffff_ffffn]){
 a.equal(u(x),tag+x);a.equal(i(Number(x)),tag+x)
}
for(const r of [false,true,0n,1n,-1n,2n<<32n,(2n<<32n)+1n,3n<<32n,1n<<49n,tag+(1n<<32n)]){
 override=r
 const expected=r===(2n<<32n)?2n<<32n:3n<<32n
 log=[];a.equal(order(1,wide),expected);a.deepEqual(log,[1n])
 a.equal(i(1),expected);override=null;a.equal(u(1n),tag+1n)
}
const missing=new WebAssembly.Instance(m,{[p]:{...host,tick:()=>{}}}).exports
a.throws(()=>missing[p+'unsigned'](0n),TypeError)
a.equal(missing[p+'unsigned'](0n),4n<<32n)
const other=new WebAssembly.Instance(m,{[p]:{...host,vote:()=>65537}}).exports
const nested=new WebAssembly.Instance(m,{[p]:{...host,vote:()=>other[p+'choose'](1)}}).exports
a.equal(nested[p+'choose'](1),65537)
const bad=new WebAssembly.Instance(m,{[p]:{...host,vote:()=>{throw Error('stop')}}}).exports
a.throws(()=>bad[p+'choose'](0),/stop/);a.equal(bad[p+'choose'](0),status(4))
reply=65537;a.equal(choose(0),65537)
"#);
    t.run("node", &["run.cjs"], true);
}

#[test]
fn host_wasm_signed_arguments_and_eliminated_imports() {
    let t = Trial::new("host-bits");
    t.write(
        "bits.lsrk",
        r#"extern fn neg(n:i64, right:i32) -> i32
extern fn dead() -> bool
pub fn source(n:i64, right:i32) -> i32:
  if false and dead(): return 1
  return neg(n:, right:)
"#,
    );
    t.run(
        LASER,
        &[
            "build",
            "bits.lsrk",
            "--release",
            "--host",
            "--target=wasm32",
            "-o",
            "bits.wasm",
        ],
        true,
    );
    t.write(
        "signed.cjs",
        r#"const a=require('node:assert/strict')
const m=new WebAssembly.Module(require('fs').readFileSync('bits.wasm'))
const meta=JSON.parse(Buffer.from(WebAssembly.Module.customSections(m,'laser.host')[0]))
a.deepEqual(meta.imports.map(i=>i.name),['neg','dead'])
const p=meta.prefix
const e=new WebAssembly.Instance(m,{[p]:{
  neg(n,i){a.equal(n,-(1n<<63n));a.equal(i,-2147483648);return (1n<<48n)+2147483648n},
  dead(){a.fail('short-circuited operation')}
}}).exports
a.equal(e[p+'source'](-(1n<<63n),-2147483648),(1n<<48n)+2147483648n)
"#,
    );
    t.run("node", &["signed.cjs"], true);
}
