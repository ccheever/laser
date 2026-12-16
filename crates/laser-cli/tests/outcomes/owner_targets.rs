//! @ref LLP 0043.033.000#one-build-route — run the artifacts, including
//! errors before publication and stale consumers on either target.
use super::{LASER, Trial};
use std::fs;

const PAGE: &str = r#"from "types.lsrk" import Item
record Found:
  present:bool
  x:u32
  y:u32
owner Page:
  rows:Arena[Item]=arena_new(0)
  fn add(x,y:u32) -> bool:
    return rows.push(Item(x:,y:))
  fn size() -> u32:
    return rows.len
  fn at(i:u32) -> Item:
    return rows.at(i)
  fn get(i:u32) -> Found:
    if i>=rows.len: return Found(present:false,x:0,y:0)
    let r=rows.at(i)
    return Found(present:true,x:r.x,y:r.y)
  fn mix(n:u8,flag:bool,a,b:Slice[u32],edit dst:Slice[u32]) -> u64:
    if flag and a.len>0 and b.len>0 and dst.len>0:
      dst[0]=a[0]+b[0]+as_u32(n)
    return 9223372036854775809
  fn fail(edit dst:Slice[u32],d:u32) -> u32:
    dst[0]=42
    let ok=rows.push(Item(x:1,y:2))
    return rows.len/d
"#;

const LOADER: &str = r#"const fs=require('node:fs'),a=require('node:assert/strict')
function load(path){
 const m=new WebAssembly.Module(fs.readFileSync(path))
 a.deepEqual(WebAssembly.Module.imports(m),[])
 const sections=WebAssembly.Module.customSections(m,'laser.owner')
 a.equal(sections.length,1)
 const meta=JSON.parse(Buffer.from(sections[0]))
 a.equal(meta.version,1)
 const e=new WebAssembly.Instance(m).exports
 const names=['begin','create','destroy','restart','end','reserve','base',...meta.methods.map(m=>'call_'+m.name)]
 a.deepEqual(Object.keys(e).sort(),['memory',...names.map(n=>meta.prefix+n)].sort())
 const k=Object.fromEntries(names.map(n=>[n,e[meta.prefix+n]]))
 let capacity=0
 const {reserve,end}=k
 k.reserve=n=>{const r=reserve(n);if(!r)capacity=Math.max(capacity,n>>>0);return r}
 k.end=()=>{const r=end();if(!r)capacity=0;return r}
 return {k,meta,e,view:()=>new DataView(e.memory.buffer,k.base()>>>0,capacity)}
}
"#;

#[test]
fn owner_targets_route_stems_and_preserve_existing_outputs() {
    let t = Trial::new("owner-routes");
    let src = "owner Queue:\n  rows:Arena[u32]=arena_new(0)\n  fn add(n:u32) -> bool:\n    return rows.push(n)\n";
    t.write("25-test.lsrk", src);
    t.write("25_test.lsrk", src);
    let native = if usize::BITS == 64 {
        "--target=native64"
    } else {
        "--target=native32"
    };
    for file in ["25-test.lsrk", "25_test.lsrk"] {
        t.run(
            LASER,
            &[
                "build",
                file,
                "--owner",
                "Queue",
                "--release",
                "--emit-abi",
                "plain",
            ],
            true,
        );
        t.run(
            LASER,
            &[
                "build",
                native,
                file,
                "--owner",
                "Queue",
                "--release",
                "--emit-abi",
                "explicit",
            ],
            true,
        );
        for ext in ["c", "h", "rs"] {
            let get = |dir: &str| fs::read(t.0.join(dir).join(file).with_extension(ext)).unwrap();
            assert_eq!(get("plain"), get("explicit"));
        }
    }
    t.write("bad-.lsrk", src);
    t.run(
        LASER,
        &[
            "build",
            "bad-.lsrk",
            "--owner",
            "Queue",
            native,
            "--emit-abi",
            "bad",
        ],
        false,
    );
    t.run(
        LASER,
        &[
            "build",
            "25-test.lsrk",
            "--owner",
            "Queue",
            native,
            "--emit-abi",
            "bad",
            "--static-lib",
            "25-test.lsrk",
        ],
        false,
    );
    assert_eq!(fs::read_to_string(t.0.join("25-test.lsrk")).unwrap(), src);
    t.write("MODX_32352D74657374.lsrk", src);
    t.run(
        LASER,
        &[
            "build",
            "MODX_32352D74657374.lsrk",
            "--owner",
            "Queue",
            native,
            "--emit-abi",
            "plain",
            "--guard-loops",
            "--guard-sums",
        ],
        true,
    );
    let guard = |name: &str| {
        fs::read_to_string(t.0.join(format!("plain/{name}.h")))
            .unwrap()
            .lines()
            .find(|s| s.starts_with("#ifndef "))
            .unwrap()
            .to_string()
    };
    assert_ne!(guard("25-test"), guard("25_test"));
    assert_ne!(guard("25-test"), guard("MODX_32352D74657374"));
    t.run(
        LASER,
        &[
            "build",
            "--owner",
            "Queue",
            "--target",
            "wasm32",
            "25-test.lsrk",
            "--release",
            "--lean",
            "-o",
            "page.wasm",
        ],
        true,
    );
    t.write(
        "run.cjs",
        &format!(
            "{LOADER}{}",
            r#"
const {k,meta,view}=load('page.wasm')
a.equal(meta.module,'25-test')
a.equal(k.begin(1),0);a.equal(k.create(0),0);a.equal(k.reserve(1),0)
a.equal(k.call_add(0,99,0),0);a.equal(view().getUint8(0),1)
a.equal(k.end(),0)
"#
        ),
    );
    t.run("node", &["run.cjs"], true);
    let saved = fs::read(t.0.join("page.wasm")).unwrap();
    for extra in [
        &["--paged"][..],
        &["--emit-abi", "wrong"],
        &["--out", "bad.wasm"],
        &["--owner", "Queue"],
        &["--wasm-export", "extra"],
        &["--target=wasm32"],
        &["--tier1-only", "--lean"],
        &["--wasm-ld-arg=--export-all"],
        &["--symbol-prefix", "q_"],
        &["25_test.lsrk"],
    ] {
        let mut args = vec![
            "build",
            "25-test.lsrk",
            "--owner",
            "Queue",
            "--target=wasm32",
            "-o",
            "page.wasm",
        ];
        args.extend(extra);
        t.run(LASER, &args, false);
    }
    t.write("25-test.lsrk","owner Queue:\n  n:u32=0\n  record Ticket:\n    x:u32\n  fn read()->Ticket:\n    return Ticket(x:n)\n");
    let log = t.run(
        LASER,
        &[
            "build",
            "25-test.lsrk",
            "--owner",
            "Queue",
            "--target=wasm32",
            "-o",
            "page.wasm",
        ],
        false,
    );
    assert!(log.contains("private owner messages"), "{log}");
    assert_eq!(fs::read(t.0.join("page.wasm")).unwrap(), saved);
}

#[test]
fn owner_targets_keep_slots_pairing_and_exchange_disjoint_across_growth() {
    let t = Trial::new("owner-page");
    t.write("page.lsrk", PAGE);
    for (fields, path) in [
        ("x:u32\n  y:u32", "page.wasm"),
        ("y:u32\n  x:u32", "swap.wasm"),
    ] {
        t.write("types.lsrk", &format!("pub record Item:\n  {fields}\n"));
        t.run(
            LASER,
            &[
                "build",
                "page.lsrk",
                "--owner",
                "Page",
                "--target=wasm32",
                "--out",
                path,
                "--release",
                "--lean",
            ],
            true,
        );
    }
    t.write("run.cjs",&format!("{LOADER}{}",r#"
const {k,meta,e,view}=load('page.wasm'),sw=load('swap.wasm'),other=load('page.wasm')
function bindItem(m){
 a.equal(m.owner,'Page')
 a.deepEqual(m.methods.find(f=>f.name==='at').result,{
   type:'record',name:'Item',origin:'types',
   fields:[{name:'x',type:'u32',offset:0},{name:'y',type:'u32',offset:4}],size:8,align:4
 })
}
bindItem(meta);a.throws(()=>bindItem(sw.meta),a.AssertionError)
a.notEqual(sw.meta.prefix,meta.prefix)
a.equal(sw.e[meta.prefix+'call_add'],undefined)
a.equal(e[sw.meta.prefix+'call_add'],undefined)
a.equal(meta.methods.find(m=>m.name=='at').result.origin,'types')
a.deepEqual(meta.methods.find(m=>m.name=='get').result.fields.map(f=>f.offset),[0,4,8])
a.deepEqual(meta.methods.find(m=>m.name=='mix').args.map(f=>f.mode),['value','value','read','read','edit'])
a.equal(k.end(),0);a.equal(k.base(),0)
for(const code of [k.create(0),k.destroy(0),k.restart(),k.reserve(1),k.call_size(0,0)])a.equal(code,1)
a.equal(k.begin(0),3);a.equal(k.begin(-1),3);a.equal(k.begin(2),0);a.equal(k.begin(1),2)
a.equal(k.create(2),3);a.equal(k.create(0),0);a.equal(k.create(0),2)
a.equal(k.call_size(0,0),3);a.equal(k.reserve(64),0)
a.equal(k.call_add(1,1,2,0),1);a.equal(k.create(1),0)
a.equal(k.call_add(0,1,2,64),3)
a.equal(k.call_size(0,0),0);a.equal(view().getUint32(0,true),0)
a.equal(k.call_get(0,0,0),0);a.equal(view().getUint8(0),0)
a.equal(k.call_add(0,0,0,0),0)
for(let i=0;i<12;i++)view().setUint8(i,255)
a.equal(k.call_get(0,0,0),0)
a.deepEqual(Array.from(new Uint8Array(e.memory.buffer,k.base(),12)),[1,...Array(11).fill(0)])
const at=e.memory.grow(1)*65536
new DataView(e.memory.buffer).setUint32(at,0x12345678,true)
const fill=()=>{for(let i=0;i<10000;i++){a.equal(k.call_add(1,i,~i,0),0);a.equal(view().getUint8(0),1)}}
fill()
a.equal(k.call_at(1,7777,8),0)
a.equal(view().getUint32(8,true),7777);a.equal(view().getInt32(12,true),~7777)
a.equal(k.reserve(200000),0);a.equal(k.reserve(8),0);a.equal(k.reserve(-1),3)
a.equal(view().getUint32(8,true),7777);a.equal(view().getUint32(199996,true),0)
a.equal(new DataView(e.memory.buffer).getUint32(at,true),0x12345678)
a.equal(k.call_size(0,0),0);a.equal(view().getUint32(0,true),1)
a.equal(other.k.call_size(0,0),1)
view().setUint32(16,5,true);view().setUint32(24,99,true)
const mix=(n=2,b=1,x=16,len=1,y=24,out=0)=>k.call_mix(0,n,b,x,len,16,1,y,2,out)
for(const status of [mix(256),mix(2,2),mix(2,1,17),mix(2,1,-4),mix(2,1,16,-1),
 mix(2,1,16,1,16),mix(2,1,16,1,24,16),mix(2,1,16,1,24,24),mix(2,1,16,1,24,4),
 mix(2,1,16,1,199996),mix(2,1,200004,0)])a.equal(status,3)
a.equal(view().getUint32(24,true),99)
a.equal(mix(2,1,200000,0),0);a.equal(mix(),0)
a.equal(view().getBigUint64(0,true),9223372036854775809n)
a.equal(view().getUint32(24,true),12)
view().setUint32(32,777,true)
a.equal(k.call_fail(1,16,1,0,32),5)
a.equal(view().getUint32(16,true),42);a.equal(view().getUint32(32,true),777)
for(const code of [k.call_size(0,0),k.call_size(3,-1),k.reserve(4),k.create(3)])a.equal(code,5)
a.equal(k.restart(),0)
let warm
for(let cycle=0;cycle<5;cycle++){
 a.equal(k.create(1),0);fill()
 a.equal(k.call_fail(1,16,1,0,32),5)
 if(cycle===4){a.equal(k.destroy(1),0);a.equal(k.destroy(1),0)}
 a.equal(k.restart(),0)
 if(!cycle)warm=e.memory.buffer.byteLength
 a.equal(e.memory.buffer.byteLength,warm)
}
a.equal(k.call_size(0,0),1);a.equal(k.create(0),0);a.equal(k.call_size(0,0),0)
a.equal(view().getUint32(0,true),0);a.equal(k.end(),0);a.equal(k.base(),0)
function cycle(){
 a.equal(k.begin(2),0);a.equal(k.reserve(200000),0);a.equal(k.create(1),0)
 fill();a.equal(k.end(),0)
}
cycle();const pages=e.memory.buffer.byteLength
for(let i=0;i<8;i++){cycle();a.equal(e.memory.buffer.byteLength,pages)}
"#));
    t.run("node", &["run.cjs"], true);
}

// @ref LLP 0043.033.001#state-machine — bound the test module's
// memory to a single allocation page above its static data and stack.
// Exercise actual growth refusal rather than just invalid requests.
#[test]
fn owner_targets_release_partial_construction_and_keep_exchange_on_refusal() {
    use laser_emit_c::{WasmBuildOptions, emit_wasm_owner, wasm::compile_storage_graph_to_wasm32};
    let t = Trial::new("owner-limit");
    let k = r#"record Row:
  x:u32
owner Store:
  first:Pool[Row]=pool_new(1280)
  second:Pool[Row]=pool_new(1280)
  fn check() -> bool:
    return true
"#;
    let (beam, schema) = laser_syntax::compact::host_owner(k, "Store").unwrap();
    let (mut m, _) = laser_ir::elaborate_k("store", &beam, &[], None);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(laser_verify::verify_module(&mut m).certify_ok);
    let unit = emit_wasm_owner(&m, &schema, "Store", true).unwrap();
    let opts = WasmBuildOptions {
        exports: unit.exports,
        ld_args: vec!["--export-memory".into(), "--max-memory=196608".into()],
        strip: true,
        custom_sections: vec![("laser.owner".into(), unit.schema.into_bytes())],
    };
    compile_storage_graph_to_wasm32(&unit.source, &[], &t.0.join("store.wasm"), "-O3", &opts)
        .unwrap();
    t.write(
        "run.cjs",
        &format!(
            "{LOADER}{}",
            r#"
const {k,e,view}=load('store.wasm')
a.equal(e.memory.buffer.byteLength,131072)
a.equal(k.begin(40),4)
for(let run=0;run<8;run++){
 a.equal(k.begin(2),0);a.equal(k.reserve(256),0)
 a.equal(view().getUint8(42),0);view().setUint8(42,99)
 const old=k.base()
 a.equal(k.create(0),0)
 for(let i=0;i<4;i++)a.equal(k.create(1),4)
 a.equal(k.reserve(65536),4)
 a.equal(k.base(),old);a.equal(view().getUint8(42),99)
 a.equal(k.call_check(0,256),3);a.equal(k.call_check(0,255),0)
 a.equal(k.call_check(1,0),1)
 a.equal(k.destroy(0),0)
 a.equal(k.create(1),0);a.equal(k.call_check(1,0),0)
 a.equal(view().getUint8(0),1)
 a.equal(k.end(),0)
}
a.equal(e.memory.buffer.byteLength,196608)
"#
        ),
    );
    t.run("node", &["run.cjs"], true);
}

#[test]
fn owner_targets_replay_the_selected_width_before_emitting_a_binding() {
    let t = Trial::new("owner-width");
    let k = "owner Words:\n  x:u32=9\n  fn value(n:u64) -> usize:\n    return usize_from_u64(n)\n";
    t.write("word.lsrk", k);
    let args = [
        "build",
        "word.lsrk",
        "--owner",
        "Words",
        "--release",
        "--lean",
        "--json",
    ];
    let build = |options: &[&str], ok| t.run(LASER, &[&args[..], options].concat(), ok);
    assert!(build(&["--emit-abi", "."], false).contains("width"));
    let wasm = build(&["--target=wasm32", "-o", "word.wasm"], true);
    assert!(wasm.contains("\"pointer_width\":32"), "{wasm}");
    t.write(
        "run.cjs",
        &format!(
            "{LOADER}{}",
            r#"
const {k,meta,view}=load("word.wasm")
a.equal(meta.methods[0].result.size,4)
a.equal(meta.methods[0].result.type,'usize32')
a.equal(k.begin(1),0);a.equal(k.create(0),0);a.equal(k.reserve(8),0)
a.equal(k.call_value(0,4294967295n,0),0);a.equal(view().getUint32(0,true),4294967295)
a.equal(k.call_value(0,4294967296n,0),5);a.equal(view().getUint32(0,true),4294967295)
a.equal(k.end(),0)
"#
        ),
    );
    t.run("node", &["run.cjs"], true);
    if usize::BITS == 64 {
        let native = build(
            &[
                "--target",
                "native64",
                "--emit-abi",
                ".",
                "--static-lib",
                "./libword.a",
            ],
            true,
        );
        assert!(native.contains("\"pointer_width\":64"), "{native}");
        t.write(
            "client.rs",
            r#"mod word;
fn main(){
    let mut s=word::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.value(0,4294967296).unwrap(),4294967296);
}"#,
        );
        t.run(
            "rustc",
            &["--edition=2024", "client.rs", "-Lnative=.", "-lstatic=word"],
            true,
        );
        t.run("./client", &[], true);
    }
}

// Same row count and no check sites. Only the fresh witness binds the
// original owner's target and private implementation to these verdicts.
#[test]
fn owner_targets_reject_stale_zero_site_witnesses() {
    use laser_ir::PointerWidth::{W32, W64};
    use laser_sunfish::{SunfishCache, blake3_hex};
    use laser_verify::{CheckedModule, lean_mask::replay_sized};
    let t = Trial::new("owner-replay");
    let bin = laser_verify::find_lean_check_bin().unwrap();
    let file = t.0.join("word.lsrw");
    let module = |width, arg: &str| {
        let k =
            format!("owner Words:\n  x:u32=9\n  fn pick(n,m:usize) -> usize:\n    return {arg}\n");
        let (beam, _) = laser_syntax::compact::host_owner(&k, "Words").unwrap();
        let (m, _) = laser_ir::elaborate_k("word", &beam, &[], Some(width));
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let hash = SunfishCache::compute_normalized_ir_hash(&m, &[]);
        let spec = blake3_hex(&SunfishCache::compute_lsri_bytes(&m));
        (m, hash, spec)
    };
    let (mut first, h, s) = module(W64, "n");
    let checked = CheckedModule::check(&mut first, &bin, &file, &h, &s).unwrap();
    assert_eq!(checked.mask().total_sites, 0);
    for (mut other, h, s) in [module(W32, "n"), module(W64, "m")] {
        let before = format!("{:?}", other.functions);
        let err = replay_sized(&mut other, &bin, &file, &h, &s).unwrap_err();
        assert!(err.contains("mismatched"), "{err}");
        assert_eq!(before, format!("{:?}", other.functions));
        let fresh =
            CheckedModule::check(&mut other, &bin, &t.0.join("other.lsrw"), &h, &s).unwrap();
        assert_eq!(fresh.mask().total_sites, 0);
    }
}

// @ref LLP 0043.040.000#revised-gate — both emitters enter through
// the same owner validation, before any Wasm argument expansion.
#[test]
fn owner_record_input_explains_the_scalar_split() {
    let t = Trial::new("owner-input");
    let simple = "record Row:\n  value:u32\nowner Queue:\n  count:u32=0\n  fn set(item:Row)->u32:\n    count=item.value\n    return count\n";
    let pair = "from \"types.lsrk\" import Entry\nowner Queue:\n  count:u32=0\n  fn remember(previous:u64,item:Entry)->u32:\n    count=item.slot\n    return count\n";
    t.write(
        "types.lsrk",
        "pub record Entry:\n  slot:u32\n  generation:u32\n",
    );
    for target in [
        &["--emit-abi", "abi"][..],
        &["--target=wasm32", "-o", "app.wasm"][..],
    ] {
        let args = [
            &["build", "app.lsrk", "--owner", "Queue", "--lean"][..],
            target,
        ]
        .concat();
        for (src, method, ty, fields) in [
            (simple, "set", "Row", "value: u32"),
            (pair, "remember", "Entry", "slot: u32, generation: u32"),
        ] {
            t.write("app.lsrk", src);
            let error = t.run(LASER, &args, false);
            for word in [
                format!("method `{method}`, parameter `item: {ty}`"),
                "plain records are result-only".into(),
                format!("fields ({fields})"),
                format!("construct `{ty}` inside the method"),
            ] {
                assert!(error.contains(&word), "{error}");
            }
        }
        let oversized =
            simple.replace("value:u32", "value:u32\n  a:u32\n  b:u32\n  c:u32\n  d:u32");
        let edit = simple.replace("item:Row", "edit item:Row");
        for (src, message) in [
            (oversized, "plain records are result-only"),
            (edit, "owner methods take named values"),
        ] {
            t.write("app.lsrk", &src);
            let log = t.run(LASER, &args, false);
            assert!(
                log.contains(message) && !log.contains("Pass the fields"),
                "{log}"
            );
        }
        t.write("app.lsrk", "owner Queue:\n  n:u32=0\n  record Ticket:\n    value:u32\n  fn issue()->Ticket:\n    return Ticket(value:n)\n  fn take(item:Ticket)->u32:\n    return item.value\n");
        let native = target[0] == "--emit-abi";
        let log = t.run(LASER, &args, native);
        assert!(!log.contains("Pass the fields"), "{log}");
        if !native {
            assert!(log.contains("native issuing session"), "{log}");
        }
        for n in [31, 59, 60] {
            // Slot + output + slice pair + one field = five additional words.
            let numbers = (0..n).map(|i| format!("n{i}:u32,")).collect::<String>();
            let parameters = format!("{numbers}bytes:Slice[u8],item:Row");
            t.write("app.lsrk", &simple.replace("item:Row", &parameters));
            let log = t.run(LASER, &args, false);
            assert!(log.contains("plain records are result-only"), "{log}");
            assert_eq!(log.contains("Pass the fields"), n + 5 <= 64, "{log}");
        }
        let split = pair
            .replace("item:Entry", "field_slot,field_gen:u32")
            .replace(
                "count=item.slot",
                "let item=Entry(slot:field_slot,generation:field_gen)\n    count=item.slot",
            );
        t.write("app.lsrk", &split);
        t.run(LASER, &args, true);
        t.write(
            "app.lsrk",
            &simple
                .replace("record Row:", "record Nested:\n  x:u32\nrecord Row:")
                .replace("value:u32", "value:Nested")
                .replace("count=item.value", "count=item.value.x"),
        );
        let log = t.run(LASER, &args, false);
        assert!(
            log.contains("private messages") && !log.contains("Pass the fields"),
            "{log}"
        );
    }
}
