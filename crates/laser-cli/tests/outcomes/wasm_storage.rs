//! @ref LLP 0041.006#rules-for-the-storage-trial
use super::{LASER, Trial};

#[test]
fn constructors_require_a_matching_owner_and_a_u32_limit() {
    let t = Trial::new("limits");
    for stmt in [
        "var a:Arena[u32]=arena_new(n)",
        "var p:Pool[Cell]=pool_new(n)",
        "var p=pool_new(3)",
        "var a:u32=arena_new(3)",
        "var a:Arena[u32]=pool_new(3)",
        "var p:Pool[Cell]=arena_new(3)",
    ] {
        t.write(
            "bad.lsrk",
            &format!(
                "record Cell:\n  value:u32\npub fn b(n:u64) -> bool:\n  {stmt}\n  return true\n"
            ),
        );
        let log = t.run(LASER, &["check", "bad.lsrk"], false);
        assert!(log.contains("LSR0105"), "{stmt} {log}");
    }
}

#[test]
fn owners_and_handles_stay_inside_wasm() {
    let t = Trial::new("owners");
    for arg in [
        "edit a:Arena[u32]",
        "edit p:Pool[Cell]",
        "h:Handle[Cell]",
        "pair:Pair",
    ] {
        t.write("bad.lsrk", &format!("record Cell:\n  value:u32\nrecord Pair:\n  h:Handle[Cell]\npub fn b({arg}) -> bool:\n  return true\n"));
        let log = t.run(
            LASER,
            &["build", "bad.lsrk", "--target=wasm32", "-o", "bad.wasm"],
            false,
        );
        assert!(log.contains("must stay inside a call"), "{arg} {log}");
        assert!(!t.0.join("bad.wasm").exists());
    }
}

#[test]
fn two_units_reuse_spills_and_preserve_host_pages_on_success_and_checked_exit() {
    let t = Trial::new("wasm-storage");
    t.write(
        "example.lsrk",
        r#"from "spill.lsrk" import fill
record Cell:
  value:u32

pub fn pool(n:u32) -> bool:
  var p:Pool[Cell]=pool_new(n)
  let first=p.insert(Cell(value:123))
  if not p.is_live(first): return false
  if not p.remove(first): return false
  let second=p.insert(Cell(value:456))
  if p.is_live(first) or not p.is_live(second): return false
  let v=p.get(second)
  return v.value==456

pub fn held(n:u32) -> u32:
  var a:Arena[u32]=arena_new(0)
  if not a.fill(n,123): return 0
  let other=fill(n)
  if a.at(0)!=123 or a.at(n-1)!=123: return 0
  return other

pub fn failure(n:u32) -> u32:
  var a:Arena[u32]=arena_new(0)
  if not a.fill(n,7): return 0
  return a.at(n)

pub fn test_both() -> bool:
  return pool(2048) and held(2048)==2048 and fill(10000)==10000
"#,
    );
    t.write(
        "spill.lsrk",
        r#"pub fn fill(n:u32) -> u32:
  facets no_gc, fuel
  var a:Arena[u32]=arena_new(0)
  for i in 0..<n:
    if not a.push(i): break
  if a.len==0: return 0
  if a.at(a.len-1)!=a.len-1: return 0
  return a.len
"#,
    );
    t.run(LASER, &["test", "example.lsrk", "--json"], true);
    t.write(
        "growth.c",
        r#"
int alternate(void) {
    LaserPool pool;
    LaserHandle h = {0};
    uint32_t v = 0;
    if (laser_pool_init(&pool, (LaserLayoutDesc){4,8,NULL}, 4)) return 1;
    if (pool.cap || pool.len || pool.heap_block || pool.off_live ||
        laser_pool_insert(&pool,&v,&h) || laser_pool_get_mut(&pool,h) ||
        laser_pool_remove(&pool,h)) return 2;
    laser_pool_drop(&pool);

    LaserArena a;
    laser_arena_init(&a, (LaserLayoutDesc){4,4,NULL}, 1032);
    for (; v < 258; v++) if (!laser_arena_push(&a,&v)) return 3;
    if (laser_arena_push(&a,&v) || a.len != 258 || a.bytes_used > 1032) return 4;
    laser_arena_drop(&a);

    uint32_t *old = laserrt_alloc(2048);
    if (!old) return 5;
    *old = 0;
    for (v=0; v<10000; v++) {
        uint32_t *next = laserrt_alloc(2048);
        if (!next) return 6;
        *next = v + 1;
        if (*old != v) return 7;
        laserrt_release(old);
        old = next;
    }
    laserrt_release(old);
    return 0;
}
"#,
    );
    let mut build = vec![
        "build",
        "example.lsrk",
        "--lean",
        "--release",
        "--target=wasm32",
        "--wasm-shim",
        "growth.c",
        "-o",
        "defaults.wasm",
    ];
    t.run(LASER, &build, true);
    build.pop();
    // @ref LLP 0041.006#stack-observation — a linker may omit the stack
    // global under --export-dynamic. Request it only for this test.
    build.extend([
        "bounded.wasm",
        "--wasm-ld-arg=--max-memory=262144",
        "--wasm-export",
        "__stack_pointer",
        "--wasm-export",
        "__heap_base",
        "--wasm-export",
        "laser_fill",
        "--wasm-export",
        "laser_pool",
        "--wasm-export",
        "laser_held",
        "--wasm-export",
        "laser_failure",
        "--wasm-export",
        "alternate",
    ]);
    t.run(LASER, &build, true);
    build.truncate(8);
    build.extend([
        "growing.wasm",
        "--wasm-export",
        "laser_fill",
        "--wasm-export",
        "laser_held",
        "--wasm-export",
        "alternate",
    ]);
    t.run(LASER, &build, true);
    t.write("check.js",r#"
const fs = require('fs'), assert = require('node:assert/strict')
function load(file) {
    const m = new WebAssembly.Module(fs.readFileSync(file))
    assert.deepEqual(WebAssembly.Module.imports(m), [])
    const e = new WebAssembly.Instance(m).exports
    assert(!Object.keys(e).some(name=>name.startsWith('laserrt_')))
    return e
}
const page=65536
const defaults=load('defaults.wasm')
assert(defaults.__heap_base.value <= 2*page)
for (const name of ['laser_fill','laser_pool','laser_held','laser_failure','alternate'])
    assert.equal(typeof defaults[name],'function')
const e=load('bounded.wasm')
assert(e.__heap_base.value <= 2*page)
const p=e.memory.grow(1)*page
assert.equal(p,2*page)
new Uint8Array(e.memory.buffer,p,page).fill(213)
const stack=e.__stack_pointer.value
function read(name,n) {
    assert.equal(e[name](n,p),0)
    return name==='laser_pool' ? new Uint8Array(e.memory.buffer)[p] : new DataView(e.memory.buffer).getUint32(p,true)
}
assert.equal(read('laser_fill',256),256)
assert.equal(read('laser_pool',1),1)
assert.equal(e.memory.buffer.byteLength,3*page)
for(let k=0;k<20;k++){
    assert.equal(read('laser_fill',12000),12000)
    assert.equal(read('laser_fill',20000),(page-32)/4)
    assert.equal(read('laser_held',2048),2048)
    assert.equal(read('laser_held',12000),4372)
    assert.equal(read('laser_held',20000),0)
    new Uint32Array(e.memory.buffer,p,1)[0]=999
    assert.equal(e.laser_failure(12000,p),1)
    assert.equal(new Uint32Array(e.memory.buffer,p,1)[0],999)
    for(const n of [0,12000,330382100,0x7fffffff,0xffffffff]) assert.equal(read('laser_pool',n),0)
    assert.equal(read('laser_pool',1000),1)
    assert.equal(e.alternate(),0)
    assert.equal(e.__stack_pointer.value,stack)
}
assert.equal(e.memory.buffer.byteLength,4*page)
assert(new Uint8Array(e.memory.buffer,p+4,page-4).every(v=>v===213))

const g=load('growing.wasm')
assert.equal(g.laser_pool,undefined)
assert.equal(g.alternate(),0)
const q=g.memory.grow(1)*page
new Uint8Array(g.memory.buffer,q,page).fill(189)
for (let i=0;i<8;i++) {
    assert.equal(g.laser_fill(90000,q),0)
    assert.equal(new Uint32Array(g.memory.buffer,q,1)[0],90000)
    assert.equal(g.laser_held(90000,q),0)
    assert.equal(new Uint32Array(g.memory.buffer,q,1)[0],90000)
}
assert(new Uint8Array(g.memory.buffer,q+4,page-4).every(v=>v===189))
"#);
    t.run("node", &["check.js"], true);
}
