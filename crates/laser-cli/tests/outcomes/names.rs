//! @ref LLP 0043.011#acceptance — exercise generated consumers directly.
//! K test arms alone do not observe shadowing in a safe Rust wrapper.
use super::{LASER, Trial};

const K: &str = r#"pub record Kw:
  default:u32
  laser_field_default:u32
  laser_field_default_:u32
  short:u32
  loop:u32
  bool:u32
  restrict:u32

@export_abi
pub fn read(signed:u32, auto:Kw) -> u32:
  var i=auto
  i.default+=signed
  return i.default+i.short+i.loop+i.restrict+i.bool+i.laser_field_default+i.laser_field_default_

@export_abi
pub fn expected(data:Slice[u8], _len_data:u32) -> u32:
  return data.len+_len_data

@export_abi
pub fn opposite(_len_data:u32,data:Slice[u8]) -> u32:
  return data.len+_len_data

@export_abi
pub fn identity(out_ret:u32) -> u32:
  return out_ret

@export_abi
pub fn name(laser_name:u32) -> u32:
  return laser_name

@export_abi
pub fn change(_len_data:u32, edit data:Slice[u8], x:Slice[u8], _len_x:u32) -> u32:
  if data.len!=0: data[0]=42
  return _len_data+_len_x+data.len+x.len

pub fn test_keyword() -> bool:
  let kw=Kw(default:1,laser_field_default:2,laser_field_default_:3,short:4,loop:5,bool:6,restrict:7)
  return read(32,kw)==60 and expected(b"abcd",33)==37 and opposite(33,b"abcd")==37 and identity(33)==33 and name(8)==8
@export_abi
fn collisions(Ok,st,Self,crate,out_ret,laser_arg_0,laser_arg_0_,laser_collisions,Some,None,loop:u32) -> u32:
  return Ok+st+Self+crate+out_ret+laser_arg_0+laser_arg_0_+laser_collisions+Some+None+loop

record Part:
  default:u32
record Outer:
  switch: Part

pub fn test_nested() -> bool:
  var m=Outer(switch:Part(default:4))
  m.switch.default=7
  return m.switch.default==7
@export_abi
fn first(edit data:Slice[Part],_len_data:u32) -> u32:
  if data.len==0: return 0
  let a=data[0]
  data[0]=Part(default:_len_data)
  return a.default+data.len
"#;

const C: &str = r#"#include "matrix.h"
#include <stddef.h>
_Static_assert(sizeof(Kw)==28 && _Alignof(Kw)==4, "Kw layout");
_Static_assert(offsetof(Kw, laser_field_0)==0, "default");
_Static_assert(offsetof(Kw, laser_field_default)==4, "unchanged");
_Static_assert(offsetof(Kw, laser_field_short)==12, "short");
int main(void) {
    Kw k = {.laser_field_0=1, .laser_field_default=2, .laser_field_default_=3,
            .laser_field_short=4, .loop=5, .laser_field_bool=6, .laser_field_restrict=7};
    uint32_t r=0;
    LaserSliceU8 a={(const uint8_t *)"abcd",4};
    if (laser_read(32,&k,&r) || r!=60) return 1;
    if (laser_expected(a,33,&r) || r!=37) return 2;
    if (laser_opposite(33,a,&r) || r!=37) return 3;
    if (laser_identity(33,&r) || r!=33) return 4;
    return 0;
}
"#;

const RUST: &str = r#"include!("matrix.rs");
fn main(){
    let k=Kw{default:1,laser_field_default:2,laser_field_default_:3,
        short:4,laser_field_loop:5,bool:6,restrict:7};
    assert_eq!(core::mem::offset_of!(Kw,default),0);
    assert_eq!(core::mem::offset_of!(Kw,laser_field_loop),16);
    assert_eq!(read(32,&k), Ok(60));
    assert_eq!(expected(b"abcd",33), Ok(37));
    assert_eq!(opposite(33,b"abcd"), Ok(37));
    assert_eq!(identity(33), Ok(33));
    assert_eq!(name(8), Ok(8));
    assert_eq!(expected(b"abcd",u32::MAX), Err(LaserError::OverflowTrap));
    let mut buf=[2,3];
    assert_eq!(change(33,&mut buf,b"abcd",11),Ok(50));
    assert_eq!(buf,[42,3]);
    let mut raw=0;
    let input=LaserSlice{ptr:b"abcd".as_ptr(),len:4};
    assert_eq!(unsafe {laser_expected(input,33,&mut raw)},0);
    assert_eq!(raw,37);
    assert_eq!(collisions(1,2,3,4,5,6,7,8,9,10,11),Ok(66));
    let mut rows=[Part{default:9},Part{default:101}];
    assert_eq!(first(&mut rows,55),Ok(11));
    assert_eq!([rows[0].default,rows[1].default],[55,101]);
}
"#;

#[test]
fn fields_and_arguments_preserve_values_across_all_consumers() {
    let t = Trial::new("caller-names");
    let build = [
        "build",
        "matrix.lsrk",
        "--release",
        "--lean",
        "--emit-abi",
        ".",
        "--static-lib",
        "./libmatrix.a",
    ];
    // Reuse the output directory and cache after a label-only change.
    t.write(
        "matrix.lsrk",
        &K.replace("_len_data", "amount").replace("out_ret", "input"),
    );
    t.run(LASER, &build, true);
    t.write("matrix.lsrk", K);
    t.run(LASER, &["test", "matrix.lsrk"], true);
    t.run(LASER, &build, true);
    t.write("client.c", C);
    t.run(
        "clang",
        &[
            "-std=c11",
            "-O3",
            "client.c",
            "./libmatrix.a",
            "-o",
            "ctest",
        ],
        true,
    );
    t.run("./ctest", &[], true);
    t.write("client.rs", RUST);
    t.run(
        "rustc",
        &[
            "--edition",
            "2024",
            "-O",
            "client.rs",
            "-L",
            "native=.",
            "-l",
            "static=matrix",
            "-o",
            "rtest",
        ],
        true,
    );
    t.run("./rtest", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "matrix.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "matrix.wasm",
        ],
        true,
    );
    t.run(
        "node",
        &[
            "-e",
            r#"
const bytes = require("fs").readFileSync("matrix.wasm")
const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const p = e.memory.grow(1)*65536
const mem = new Uint8Array(e.memory.buffer)
for (let f of [e.laser_test_keyword,e.laser_test_nested]) {
    mem[p]=0
    if(f(p)!==0 || mem[p]!==1) process.exit(1)
}
"#,
        ],
        true,
    );
}

#[test]
fn imported_fields_and_prototype_labels_share_their_foreign_spelling() {
    let t = Trial::new("import-names");
    t.write("fields.lsrk", "pub record Row:\n  switch:u32\n  laser_field_switch:u32\npub fn total(signed:u32, Row:u32, x:Row) -> u32:\n  return signed+Row+x.switch+x.laser_field_switch\n");
    t.write("app.lsrk", "from \"fields.lsrk\" import total, Row\npub fn test_sum() -> bool:\n  return total(signed:1,Row:2,x:Row(switch:3,laser_field_switch:4))==10\n");
    t.run(LASER, &["test", "app.lsrk"], true);
}
