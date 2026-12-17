//! @ref LLP 0049.009.000#panel-resolution — a second independent shape,
//! an equal-extent pair and a simultaneous exchange without an empty slot.
use super::{LASER, Trial};

const PROVIDER: &str = r#"@export_abi
pub fn first(data:Slice[u64])->u64:
  facets no_gc
  certify no_alloc
  if data.len==0: return 0
  return data[0]

@export_abi
pub fn combine(x,y:u64)->u64:
  unsafe asm arm64 block inputs x0 x1 output x9 "eor x9, x0, x1"
  facets no_gc
  certify no_alloc
  return x^y
"#;

const SOURCE: &str = r#"from "unit.lsrk" import first

storage Group(size:u32):
  left: Buffer[u64,3*size]
  right: Buffer[u64,size]
  tail: Buffer[u64,size]
  tag: u64
  flags: u64

pub fn try_new(edit g:Group,n:u32)->u64:
  if g.live: return 2
  if not g.acquire(n): return 0
  return 1

pub fn try_drop(edit g:Group)->u64:
  if not g.live: return 0
  g.release()
  return 1

pub fn try_first(g:Group)->u64:
  if not g.live: return 7
  let v=first(data:g.tail)
  return v

pub fn try_swap(edit a:Group,edit b:Group,cancel:u32)->u64:
  if not a.live: return 0
  if not b.live: return 0
  let left=a.take()
  let right=b.take()
  if cancel!=0:
    b.put(right)
    a.put(left)
    return 2
  a.put(right)
  let again=a.take()
  b.put(left)
  a.put(again)
  return 1
"#;

const HOST: &str = r#"#include "unit.h"
#include "unit.h"
#include <assert.h>
#include <string.h>

static uint64_t pool[12][12];
static uint64_t counts[12];
static int calls, drops, freed[12], fail;
uint64_t *lease(uint64_t count) {
    int i=calls++;
    counts[i]=count;
    if(calls==fail) return 0;
    assert(count<=12);
    for(int j=0;j<12;j++) pool[i][j]=101+i;
    return pool[i];
}
void release(uint64_t *p) {
    for(int i=0;i<calls;i++) if(p==pool[i]) {
        freed[drops++]=i;
        return;
    }
    assert(0);
}
int main(void) {
    uint64_t a[6]={0},b[6]={0},zero[6]={0};
    assert(try_new(a,UINT32_MAX/3+1)==0 && !calls);
    fail=1;
    assert(try_new(a,UINT32_MAX/3)==0 && calls==1 && counts[0]==UINT32_MAX);
    for(fail=1;fail<=3;fail++){
        calls=drops=0;
        assert(try_new(a,4)==0 && calls==fail && drops==fail-1);
        for(int i=0;i<drops;i++) assert(freed[i]==drops-1-i);
        assert(!memcmp(a,zero,sizeof(a)));
    }
    calls=drops=fail=0;
    assert(try_new(a,0)==1 && try_new(a,1)==2);
    assert(!counts[0] && !counts[1] && !counts[2] && try_first(a)==0);
    assert(try_new(b,4)==1 && counts[3]==12 && counts[4]==4 && counts[5]==4);
    assert(try_first(b)==106 && !b[4] && !b[5] && calls==6);
    uint64_t x[6], y[6];
    memcpy(x,a,sizeof(x)); memcpy(y,b,sizeof(y));
    assert(try_swap(a,b,1)==2 && !memcmp(a,x,sizeof(a)) && !memcmp(b,y,sizeof(b)));
    assert(try_swap(a,b,0)==1 && !memcmp(a,y,sizeof(a)) && !memcmp(b,x,sizeof(b)));
    assert(try_first(a)==106 && try_first(b)==0);
    assert(try_drop(a)==1 && try_drop(b)==1 && try_drop(b)==0 && try_first(b)==7);
    assert(drops==6 && !memcmp(a,zero,sizeof(a)) && !memcmp(b,zero,sizeof(b)));
    for(int i=0;i<6;i++) assert(freed[i]==5-i);
}
"#;

#[test]
fn native_storage() {
    let t = Trial::new("native-storage");
    t.write("unit.lsrk", PROVIDER);
    t.write("caller.lsrk", SOURCE);
    t.write("host.c", HOST);
    assert!(
        t.run(
            LASER,
            &["check", "unit.lsrk", "--storage", "caller.lsrk"],
            false
        )
        .contains("--storage requires")
    );
    let args = [
        "build",
        "--storage",
        "caller.lsrk",
        "unit.lsrk",
        "--release",
        "--portable-blocks",
        "--emit-abi",
        "out",
        "--static-lib",
        "out/lib.a",
        "--json",
    ];
    t.write("caller.lsrk", &SOURCE.replace("unit.lsrk", "missing.lsrk"));
    assert!(t.run(LASER, &args, false).contains("expected sibling"));
    assert!(!t.0.join("out").exists());
    t.write(
        "caller.lsrk",
        &SOURCE.replace("b.put(left)", "b.put(right)"),
    );
    assert!(t.run(LASER, &args, false).contains("consumed token"));
    assert!(!t.0.join("out").exists());
    for reserved in ["v1_0", "uint64_t", "laser_first"] {
        t.write("caller.lsrk", &SOURCE.replace("try_new", reserved));
        assert!(
            t.run(LASER, &args, false)
                .contains("unique prefixed storage name")
        );
        assert!(!t.0.join("out").exists());
    }
    t.write("caller.lsrk", SOURCE);
    let report = t.run(LASER, &args, true);
    assert!(report.contains(r#""verified_by_lean":false"#));
    t.run(
        "clang",
        &[
            "-std=c11",
            "-O3",
            "-Iout",
            "host.c",
            "out/lib.a",
            "-o",
            "trial",
        ],
        true,
    );
    t.run("./trial", &[], true);
}
