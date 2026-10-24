# Conformance record — Studio A, 2026-10-24

[observed] The recorded hardware conformance run of the Arm64 model in
`validator/Validator/Arm64/` (LLP 0002.003 §3.1: this record is part of the
trusted base). The harness and form list were built on Studio B from commit
`ae815614bf0e272e894d11863a55b60c0743ebd9` and copied to Studio A, which
only executed them; the Lean checker (`lake exe conformance`) ran on
Studio B on the copied results.

| Item | Value |
|---|---|
| Machine | Apple M5 Ultra, Mac17,15 (Studio A), macOS 27.0.1 (26A434), Darwin 27.0.0 |
| Harness run | 2026-10-24T18:32:22Z – 18:32:29Z, load average 2.96 / 2.84 / 2.84, exit 0 |
| Command | `./harness --templates forms.tsv --seed 20261024 --cases-per-form 256` |
| `harness.c` sha256 | `e71437ac4b4dcaf69ed97fe94211b7178a5a69fc7afcf8dd7557dde4628f427c` |
| `harness` (clang -O2) sha256 | `d0f9afd57b46b8c3fb0fdd41e3e5e09f55879c953d4e0a7bdbf337618a0f67e6` |
| `forms.tsv` sha256 | `a4fee56aee11b8965d0254ad22f6131f59f84709fac8c4621eb44972156b2061` |
| `results.jsonl` sha256 (606 MB, not committed) | `97a8b39718fa49f325edc898bc7b05b7cb86c747743e32b0f8b85f73afc1c02a` |
| Checker | 155 s; exit 0; no diffs |
| **Result** | **192 of 192 forms covered; 49,152 cases; 49,152 pass; 0 fail** |

[observed] Each form received 256 cases with sampled encodings (registers,
immediates, conditions, lanes) and random register, flag, vector and
scratch-memory states. Coverage limits are in [README.md](README.md):
exceptions, faults, alignment faults, system registers other than NZCV and
concurrency are outside the model and the record.

## Per-form results

```
str.b.unsigned: cases=256 passes=256 failures=0
str.b.register: cases=256 passes=256 failures=0
str.b.pre: cases=256 passes=256 failures=0
str.b.post: cases=256 passes=256 failures=0
ldr.b.unsigned: cases=256 passes=256 failures=0
ldr.b.register: cases=256 passes=256 failures=0
ldr.b.pre: cases=256 passes=256 failures=0
ldr.b.post: cases=256 passes=256 failures=0
ldr.b.unscaled: cases=256 passes=256 failures=0
str.h.unsigned: cases=256 passes=256 failures=0
str.h.register: cases=256 passes=256 failures=0
str.h.pre: cases=256 passes=256 failures=0
str.h.post: cases=256 passes=256 failures=0
ldr.h.unsigned: cases=256 passes=256 failures=0
ldr.h.register: cases=256 passes=256 failures=0
ldr.h.pre: cases=256 passes=256 failures=0
ldr.h.post: cases=256 passes=256 failures=0
str.w.unsigned: cases=256 passes=256 failures=0
str.w.register: cases=256 passes=256 failures=0
str.w.pre: cases=256 passes=256 failures=0
str.w.post: cases=256 passes=256 failures=0
str.w.unscaled: cases=256 passes=256 failures=0
ldr.w.unsigned: cases=256 passes=256 failures=0
ldr.w.register: cases=256 passes=256 failures=0
ldr.w.pre: cases=256 passes=256 failures=0
ldr.w.post: cases=256 passes=256 failures=0
ldr.w.unscaled: cases=256 passes=256 failures=0
str.x.unsigned: cases=256 passes=256 failures=0
str.x.register: cases=256 passes=256 failures=0
str.x.pre: cases=256 passes=256 failures=0
str.x.post: cases=256 passes=256 failures=0
str.x.unscaled: cases=256 passes=256 failures=0
ldr.x.unsigned: cases=256 passes=256 failures=0
ldr.x.register: cases=256 passes=256 failures=0
ldr.x.pre: cases=256 passes=256 failures=0
ldr.x.post: cases=256 passes=256 failures=0
ldr.x.unscaled: cases=256 passes=256 failures=0
str.q.unsigned: cases=256 passes=256 failures=0
str.q.register: cases=256 passes=256 failures=0
str.q.pre: cases=256 passes=256 failures=0
str.q.post: cases=256 passes=256 failures=0
ldr.q.unsigned: cases=256 passes=256 failures=0
ldr.q.register: cases=256 passes=256 failures=0
ldr.q.pre: cases=256 passes=256 failures=0
ldr.q.post: cases=256 passes=256 failures=0
stp.w32.post: cases=256 passes=256 failures=0
stp.w32.offset: cases=256 passes=256 failures=0
stp.w32.pre: cases=256 passes=256 failures=0
ldp.w32.post: cases=256 passes=256 failures=0
ldp.w32.offset: cases=256 passes=256 failures=0
ldp.w32.pre: cases=256 passes=256 failures=0
add.w32.imm: cases=256 passes=256 failures=0
add.w32.shift: cases=256 passes=256 failures=0
add.w32.extend: cases=256 passes=256 failures=0
adds.w32.imm: cases=256 passes=256 failures=0
adds.w32.shift: cases=256 passes=256 failures=0
adds.w32.extend: cases=256 passes=256 failures=0
sub.w32.imm: cases=256 passes=256 failures=0
sub.w32.shift: cases=256 passes=256 failures=0
sub.w32.extend: cases=256 passes=256 failures=0
subs.w32.imm: cases=256 passes=256 failures=0
subs.w32.shift: cases=256 passes=256 failures=0
subs.w32.extend: cases=256 passes=256 failures=0
and.w32.shift: cases=256 passes=256 failures=0
and.w32.imm: cases=256 passes=256 failures=0
orr.w32.shift: cases=256 passes=256 failures=0
orr.w32.imm: cases=256 passes=256 failures=0
eor.w32.shift: cases=256 passes=256 failures=0
eor.w32.imm: cases=256 passes=256 failures=0
ands.w32.shift: cases=256 passes=256 failures=0
ands.w32.imm: cases=256 passes=256 failures=0
bic.w32.shift: cases=256 passes=256 failures=0
orn.w32.shift: cases=256 passes=256 failures=0
movn.w32: cases=256 passes=256 failures=0
movz.w32: cases=256 passes=256 failures=0
movk.w32: cases=256 passes=256 failures=0
sbfm.w32: cases=256 passes=256 failures=0
ubfm.w32: cases=256 passes=256 failures=0
lslv.w32: cases=256 passes=256 failures=0
lsrv.w32: cases=256 passes=256 failures=0
asrv.w32: cases=256 passes=256 failures=0
madd.w32: cases=256 passes=256 failures=0
msub.w32: cases=256 passes=256 failures=0
rbit.w32: cases=256 passes=256 failures=0
clz.w32: cases=256 passes=256 failures=0
rev.w32: cases=256 passes=256 failures=0
cbz.w32: cases=256 passes=256 failures=0
cbnz.w32: cases=256 passes=256 failures=0
ccmn.w32.reg: cases=256 passes=256 failures=0
ccmn.w32.imm: cases=256 passes=256 failures=0
ccmp.w32.reg: cases=256 passes=256 failures=0
ccmp.w32.imm: cases=256 passes=256 failures=0
csel.w32: cases=256 passes=256 failures=0
csinc.w32: cases=256 passes=256 failures=0
csinv.w32: cases=256 passes=256 failures=0
csneg.w32: cases=256 passes=256 failures=0
stp.x64.post: cases=256 passes=256 failures=0
stp.x64.offset: cases=256 passes=256 failures=0
stp.x64.pre: cases=256 passes=256 failures=0
ldp.x64.post: cases=256 passes=256 failures=0
ldp.x64.offset: cases=256 passes=256 failures=0
ldp.x64.pre: cases=256 passes=256 failures=0
add.x64.imm: cases=256 passes=256 failures=0
add.x64.shift: cases=256 passes=256 failures=0
add.x64.extend: cases=256 passes=256 failures=0
adds.x64.imm: cases=256 passes=256 failures=0
adds.x64.shift: cases=256 passes=256 failures=0
adds.x64.extend: cases=256 passes=256 failures=0
sub.x64.imm: cases=256 passes=256 failures=0
sub.x64.shift: cases=256 passes=256 failures=0
sub.x64.extend: cases=256 passes=256 failures=0
subs.x64.imm: cases=256 passes=256 failures=0
subs.x64.shift: cases=256 passes=256 failures=0
subs.x64.extend: cases=256 passes=256 failures=0
and.x64.shift: cases=256 passes=256 failures=0
and.x64.imm: cases=256 passes=256 failures=0
orr.x64.shift: cases=256 passes=256 failures=0
orr.x64.imm: cases=256 passes=256 failures=0
eor.x64.shift: cases=256 passes=256 failures=0
eor.x64.imm: cases=256 passes=256 failures=0
ands.x64.shift: cases=256 passes=256 failures=0
ands.x64.imm: cases=256 passes=256 failures=0
bic.x64.shift: cases=256 passes=256 failures=0
orn.x64.shift: cases=256 passes=256 failures=0
movn.x64: cases=256 passes=256 failures=0
movz.x64: cases=256 passes=256 failures=0
movk.x64: cases=256 passes=256 failures=0
sbfm.x64: cases=256 passes=256 failures=0
ubfm.x64: cases=256 passes=256 failures=0
lslv.x64: cases=256 passes=256 failures=0
lsrv.x64: cases=256 passes=256 failures=0
asrv.x64: cases=256 passes=256 failures=0
madd.x64: cases=256 passes=256 failures=0
msub.x64: cases=256 passes=256 failures=0
rbit.x64: cases=256 passes=256 failures=0
clz.x64: cases=256 passes=256 failures=0
rev.x64: cases=256 passes=256 failures=0
cbz.x64: cases=256 passes=256 failures=0
cbnz.x64: cases=256 passes=256 failures=0
ccmn.x64.reg: cases=256 passes=256 failures=0
ccmn.x64.imm: cases=256 passes=256 failures=0
ccmp.x64.reg: cases=256 passes=256 failures=0
ccmp.x64.imm: cases=256 passes=256 failures=0
csel.x64: cases=256 passes=256 failures=0
csinc.x64: cases=256 passes=256 failures=0
csinv.x64: cases=256 passes=256 failures=0
csneg.x64: cases=256 passes=256 failures=0
adr: cases=256 passes=256 failures=0
adrp: cases=256 passes=256 failures=0
ldr.x.literal: cases=256 passes=256 failures=0
ldr.q.literal: cases=256 passes=256 failures=0
ld1.base: cases=256 passes=256 failures=0
st1.base: cases=256 passes=256 failures=0
ld1.post: cases=256 passes=256 failures=0
b: cases=256 passes=256 failures=0
bl: cases=256 passes=256 failures=0
b.cond: cases=256 passes=256 failures=0
tbz: cases=256 passes=256 failures=0
tbnz: cases=256 passes=256 failures=0
br: cases=256 passes=256 failures=0
ret: cases=256 passes=256 failures=0
movi.16b: cases=256 passes=256 failures=0
movi.d.zero: cases=256 passes=256 failures=0
dup.gp: cases=256 passes=256 failures=0
dup.lane: cases=256 passes=256 failures=0
tbl: cases=256 passes=256 failures=0
cmeq.reg: cases=256 passes=256 failures=0
cmeq.zero: cases=256 passes=256 failures=0
cmhi: cases=256 passes=256 failures=0
cmhs: cases=256 passes=256 failures=0
and.vec: cases=256 passes=256 failures=0
orr.vec: cases=256 passes=256 failures=0
eor.vec: cases=256 passes=256 failures=0
bic.vec: cases=256 passes=256 failures=0
orn.vec: cases=256 passes=256 failures=0
not.vec: cases=256 passes=256 failures=0
ushr.16b: cases=256 passes=256 failures=0
ushr.8h: cases=256 passes=256 failures=0
shl.16b: cases=256 passes=256 failures=0
shl.8h: cases=256 passes=256 failures=0
shrn: cases=256 passes=256 failures=0
addv: cases=256 passes=256 failures=0
umaxv: cases=256 passes=256 failures=0
uminv: cases=256 passes=256 failures=0
umov.b: cases=256 passes=256 failures=0
umov.d: cases=256 passes=256 failures=0
fmov.x: cases=256 passes=256 failures=0
fmov.w: cases=256 passes=256 failures=0
ins.b: cases=256 passes=256 failures=0
ins.s: cases=256 passes=256 failures=0
ins.d: cases=256 passes=256 failures=0
ext: cases=256 passes=256 failures=0
TOTAL forms=192 covered=192 cases=49152 passes=49152 failures=0 invalid=0 missing=0 replay=0
```
