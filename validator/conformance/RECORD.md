# Conformance record — Studio A, 2026-10-24 (second recording)

[observed] The recorded hardware conformance run of the Arm64 model in
`validator/Validator/Arm64/` (LLP 0002.003 §3.1: this record is part of the
trusted base). It supersedes the first recording of 18:32 UTC, whose
sampling two blind reviews (Sol, Grok) found too narrow: the word always on
a page boundary, PC-relative displacements with zero low bits and small
magnitudes, unsigned `imm12` high bits never set, no XZR or aliased index,
X28 never a destination, SP writeback always 16-aligned, and memory outside
the scratch window unchecked. The harness now samples all of those,
enforces per-form field coverage, and a kernel-checked frame theorem
(`Arm64.Conformance.exec_frame`) covers memory outside scratch. Ranges and
exclusions per form are in [README.md](README.md).

[observed] The harness and form list were built on Studio B from commit
`29d316ed4b1b7a83fa24a5e411fd8b1b4b5f20d0` and copied to Studio A, which only executed them; the
Lean checker ran on Studio B on the copied results.

| Item | Value |
|---|---|
| Machine | Apple M5 Ultra (Studio A), macOS 27.0.1 |
| Harness run | 2026-10-24T19:26:18Z – 2026-10-24T19:26:25Z, load average at start 5.90 15.19 24.24, exit 0 |
| Command | `./harness --templates forms.tsv --seed 20261024 --cases-per-form 256` |
| `harness.c` sha256 | `36eab54719d2df88e3ab1d65d69ec25c5305b60e076e1c61f43c50850a9b5c29` |
| `harness` (clang -O2) sha256 | `2213379e92f836ebe58d3969cd062fdc28fb79d86e4aeec7e50adcab302c67c0` |
| `forms.tsv` sha256 | `d92f74aca318e264ed7f65a453766118e29b90366b73f361436c98c53bbfa585` |
| `results.jsonl` sha256 (not committed) | `fb44ed1b95d66712d2aab0649aa6abf0127d83228e020d8de1c52c50ab85f141` |
| SP probes | misaligned SP as a base: SIGBUS (signal 10); pre/post-index writeback to SP+1: no fault |
| Checker | 157 s; exit 0; no diffs; no coverage failures |
| **Result** | **192 of 192 forms covered; 49,152 cases; 49,152 pass; 0 fail; 0 coverage failures** |

## Per-form results and coverage

```
str.b.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4
str.b.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=221 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
str.b.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
str.b.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
ldr.b.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
ldr.b.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
ldr.b.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
ldr.b.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=255 outcomes=false/true pcOffsets=231 pcQuarters=4
ldr.b.unscaled: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
str.h.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=234 pcQuarters=4
str.h.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=221 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
str.h.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=236 pcQuarters=4
str.h.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
ldr.h.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldr.h.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=255 outcomes=false/true pcOffsets=228 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
ldr.h.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=236 pcQuarters=4
ldr.h.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=237 pcQuarters=4
str.w.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
str.w.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=219 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
str.w.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
str.w.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
str.w.unscaled: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=222 pcQuarters=4
ldr.w.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldr.w.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
ldr.w.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=243 pcQuarters=4
ldr.w.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldr.w.unscaled: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=233 pcQuarters=4
str.x.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
str.x.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
str.x.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
str.x.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
str.x.unscaled: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=255 outcomes=false/true pcOffsets=227 pcQuarters=4
ldr.x.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
ldr.x.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
ldr.x.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=221 pcQuarters=4
ldr.x.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
ldr.x.unscaled: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=220 pcQuarters=4
str.q.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=235 pcQuarters=4
str.q.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
str.q.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
str.q.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldr.q.unsigned: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
ldr.q.register: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] option=[2:yes,3:yes,6:yes,7:yes] scaled=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4 zr=true alias=true positiveLarge=true negativeLarge=true
ldr.q.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=217 pcQuarters=4
ldr.q.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm9=[256:yes,0:yes,255:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
stp.w32.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=222 pcQuarters=4
stp.w32.offset: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=235 pcQuarters=4
stp.w32.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
ldp.w32.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldp.w32.offset: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4
ldp.w32.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
add.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
add.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
add.w32.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=235 pcQuarters=4
adds.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
adds.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
adds.w32.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=222 pcQuarters=4
sub.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
sub.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
sub.w32.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=240 pcQuarters=4
subs.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
subs.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
subs.w32.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4
and.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
and.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,30:yes,60:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
orr.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
orr.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,30:yes,60:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
eor.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
eor.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,30:yes,60:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
ands.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
ands.w32.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,30:yes,60:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
bic.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
orn.w32.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=233 pcQuarters=4
movn.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm16=[0:yes,32767:yes,65535:yes] hw=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
movz.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm16=[0:yes,32767:yes,65535:yes] hw=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
movk.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm16=[0:yes,32767:yes,65535:yes] hw=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
sbfm.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,15:yes,31:yes] imms=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=220 pcQuarters=4
ubfm.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,15:yes,31:yes] imms=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
lslv.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=255 outcomes=false/true pcOffsets=225 pcQuarters=4
lsrv.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=253 outcomes=false/true pcOffsets=222 pcQuarters=4
asrv.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
madd.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] ra=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
msub.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] ra=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
rbit.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=222 outcomes=false/true pcOffsets=229 pcQuarters=4
clz.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=237 outcomes=false/true pcOffsets=229 pcQuarters=4
rev.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=223 outcomes=false/true pcOffsets=228 pcQuarters=4
cbz.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[262144:yes,262143:yes,11:yes] distinct=256 outcomes=true/true pcOffsets=226 pcQuarters=4
cbnz.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[262144:yes,262143:yes,11:yes] distinct=256 outcomes=true/true pcOffsets=228 pcQuarters=4
ccmn.w32.reg: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
ccmn.w32.imm: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] imm5=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
ccmp.w32.reg: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
ccmp.w32.imm: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] imm5=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
csel.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=222 pcQuarters=4
csinc.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
csinv.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
csneg.w32: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=220 pcQuarters=4
stp.x64.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
stp.x64.offset: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
stp.x64.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldp.x64.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
ldp.x64.offset: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
ldp.x64.pre: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rt2=[0:yes,15:yes,28:yes,31:yes] imm7=[64:yes,0:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=217 pcQuarters=4
add.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
add.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4
add.x64.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=221 pcQuarters=4
adds.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
adds.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=239 pcQuarters=4
adds.x64.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4
sub.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=234 pcQuarters=4
sub.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
sub.x64.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
subs.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] imm12=[0:yes,2047:yes,4095:yes] shift12=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
subs.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,2:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
subs.x64.extend: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] extend=[0:yes,3:yes,7:yes] amount=[0:yes,2:yes,4:yes] distinct=256 outcomes=false/true pcOffsets=225 pcQuarters=4
and.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
and.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,31:yes,62:yes] N=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=232 pcQuarters=4
orr.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
orr.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,31:yes,62:yes] N=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=220 pcQuarters=4
eor.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
eor.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,31:yes,62:yes] N=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
ands.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
ands.x64.imm: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,31:yes,62:yes] N=[0:yes,1:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
bic.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
orn.x64.shift: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] shift=[0:yes,1:yes,3:yes] amount=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=233 pcQuarters=4
movn.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm16=[0:yes,32767:yes,65535:yes] hw=[0:yes,1:yes,3:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
movz.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm16=[0:yes,32767:yes,65535:yes] hw=[0:yes,1:yes,3:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
movk.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm16=[0:yes,32767:yes,65535:yes] hw=[0:yes,1:yes,3:yes] distinct=256 outcomes=false/true pcOffsets=220 pcQuarters=4
sbfm.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
ubfm.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] immr=[0:yes,31:yes,63:yes] imms=[0:yes,31:yes,63:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
lslv.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=254 outcomes=false/true pcOffsets=234 pcQuarters=4
lsrv.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=227 pcQuarters=4
asrv.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=254 outcomes=false/true pcOffsets=222 pcQuarters=4
madd.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] ra=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=233 pcQuarters=4
msub.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] ra=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
rbit.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=227 outcomes=false/true pcOffsets=231 pcQuarters=4
clz.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=225 outcomes=false/true pcOffsets=221 pcQuarters=4
rev.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=222 outcomes=false/true pcOffsets=237 pcQuarters=4
cbz.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[262144:yes,262143:yes,11:yes] distinct=256 outcomes=true/true pcOffsets=228 pcQuarters=4
cbnz.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[262144:yes,262143:yes,11:yes] distinct=256 outcomes=true/true pcOffsets=223 pcQuarters=4
ccmn.x64.reg: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=224 pcQuarters=4
ccmn.x64.imm: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] imm5=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=219 pcQuarters=4
ccmp.x64.reg: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
ccmp.x64.imm: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] nzcv=[0:yes,7:yes,15:yes] imm5=[0:yes,15:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
csel.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
csinc.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
csinv.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=230 pcQuarters=4
csneg.x64: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] cond=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
adr: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm21=[1048576:yes,0:yes,1048575:yes] distinct=256 outcomes=false/true pcOffsets=229 pcQuarters=4
adrp: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm21=[1048576:yes,0:yes,1048575:yes] distinct=256 outcomes=false/true pcOffsets=228 pcQuarters=4
ldr.x.literal: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[262144:yes,262143:yes,11:yes] distinct=256 outcomes=false/true pcOffsets=226 pcQuarters=4
ldr.q.literal: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[262144:yes,262143:yes,11:yes] distinct=255 outcomes=false/true pcOffsets=231 pcQuarters=4
ld1.base: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=221 outcomes=false/true pcOffsets=233 pcQuarters=4
st1.base: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=232 outcomes=false/true pcOffsets=224 pcQuarters=4
ld1.post: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=228 outcomes=false/true pcOffsets=230 pcQuarters=4
b: cases=256 passes=256 failures=0 coverage=pass disp=[33554432:yes,33554431:yes,11:yes] distinct=256 outcomes=true/false pcOffsets=228 pcQuarters=4
bl: cases=256 passes=256 failures=0 coverage=pass disp=[33554432:yes,33554431:yes,11:yes] distinct=256 outcomes=true/false pcOffsets=225 pcQuarters=4
b.cond: cases=256 passes=256 failures=0 coverage=pass cond=[0:yes,7:yes,15:yes] disp=[262144:yes,262143:yes,11:yes] distinct=256 outcomes=true/true pcOffsets=231 pcQuarters=4
tbz: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[8192:yes,8191:yes,11:yes] bit=[0:yes,15:yes,31:yes] bitHi=[0:yes,1:yes] distinct=256 outcomes=true/true pcOffsets=228 pcQuarters=4
tbnz: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] disp=[8192:yes,8191:yes,11:yes] bit=[0:yes,15:yes,31:yes] bitHi=[0:yes,1:yes] distinct=256 outcomes=true/true pcOffsets=227 pcQuarters=4
br: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,30:yes] distinct=30 outcomes=true/false pcOffsets=224 pcQuarters=4
ret: cases=256 passes=256 failures=0 coverage=pass rn=[0:yes,15:yes,28:yes,30:yes] distinct=30 outcomes=true/false pcOffsets=230 pcQuarters=4
movi.16b: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] imm8=[0:yes,127:yes,255:yes] distinct=251 outcomes=false/true pcOffsets=234 pcQuarters=4
movi.d.zero: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] distinct=32 outcomes=false/true pcOffsets=229 pcQuarters=4
dup.gp: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=230 outcomes=false/true pcOffsets=235 pcQuarters=4
dup.lane: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,7:yes,15:yes] distinct=254 outcomes=false/true pcOffsets=223 pcQuarters=4
tbl: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=255 outcomes=false/true pcOffsets=217 pcQuarters=4
cmeq.reg: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
cmeq.zero: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=226 outcomes=false/true pcOffsets=233 pcQuarters=4
cmhi: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=255 outcomes=false/true pcOffsets=227 pcQuarters=4
cmhs: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=219 pcQuarters=4
and.vec: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=255 outcomes=false/true pcOffsets=228 pcQuarters=4
orr.vec: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=256 outcomes=false/true pcOffsets=231 pcQuarters=4
eor.vec: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=255 outcomes=false/true pcOffsets=226 pcQuarters=4
bic.vec: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=253 outcomes=false/true pcOffsets=218 pcQuarters=4
orn.vec: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] distinct=255 outcomes=false/true pcOffsets=225 pcQuarters=4
not.vec: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=230 outcomes=false/true pcOffsets=228 pcQuarters=4
ushr.16b: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] shiftImm=[0:yes,3:yes,7:yes] distinct=252 outcomes=false/true pcOffsets=230 pcQuarters=4
ushr.8h: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] shiftImm=[0:yes,7:yes,15:yes] distinct=255 outcomes=false/true pcOffsets=234 pcQuarters=4
shl.16b: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] shiftImm=[0:yes,3:yes,7:yes] distinct=250 outcomes=false/true pcOffsets=226 pcQuarters=4
shl.8h: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] shiftImm=[0:yes,7:yes,15:yes] distinct=254 outcomes=false/true pcOffsets=219 pcQuarters=4
shrn: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] shiftImm=[0:yes,3:yes,7:yes] distinct=250 outcomes=false/true pcOffsets=228 pcQuarters=4
addv: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=224 outcomes=false/true pcOffsets=217 pcQuarters=4
umaxv: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=227 outcomes=false/true pcOffsets=223 pcQuarters=4
uminv: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=231 outcomes=false/true pcOffsets=227 pcQuarters=4
umov.b: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,7:yes,15:yes] distinct=251 outcomes=false/true pcOffsets=221 pcQuarters=4
umov.d: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,1:yes] distinct=249 outcomes=false/true pcOffsets=221 pcQuarters=4
fmov.x: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=233 outcomes=false/true pcOffsets=223 pcQuarters=4
fmov.w: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] distinct=226 outcomes=false/true pcOffsets=233 pcQuarters=4
ins.b: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,7:yes,15:yes] distinct=253 outcomes=false/true pcOffsets=227 pcQuarters=4
ins.s: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,1:yes,3:yes] distinct=245 outcomes=false/true pcOffsets=224 pcQuarters=4
ins.d: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,1:yes] distinct=241 outcomes=false/true pcOffsets=226 pcQuarters=4
ext: cases=256 passes=256 failures=0 coverage=pass rd=[0:yes,15:yes,28:yes,31:yes] rn=[0:yes,15:yes,28:yes,31:yes] rm=[0:yes,15:yes,28:yes,31:yes] lane=[0:yes,7:yes,15:yes] distinct=256 outcomes=false/true pcOffsets=223 pcQuarters=4
TOTAL forms=192 covered=192 cases=49152 passes=49152 failures=0 invalid=0 missing=0 coverage_failures=0 replay=0
```

## Instruction-semantics source pins

[observed] The SHA-256 pins below were computed on 2026-10-26 from
`git show 29d316ed4b1b7a83fa24a5e411fd8b1b4b5f20d0:<path>` and compared
byte-for-byte with the current files. They identify the instruction semantics
at the revision recorded above, including its shared memory vocabulary.
This adds source identification to the existing hardware evidence; no hardware
run was repeated. `laser audit` checks these hashes directly, so it also works
in a source archive or a shallow checkout without the recording commit.

| Repository path | SHA-256 at the recorded revision |
|---|---|
| `validator/Validator/Core.lean` | `a26e3d31d5f4b98d7b26690bfe0c9104d928f25adb42d7d8e23143d62fa4f7af` |
| `validator/Validator/Arm64.lean` | `73a435dd9767c959a2584398007bd6ece063c814f6ae607df74e0e4897fb896f` |
| `validator/Validator/Arm64/Types.lean` | `45f074ebc773084d4ab3cebd81aa3d4814355fe5e827fff0074c3bac68485d7d` |
| `validator/Validator/Arm64/Decode.lean` | `89fcdd8902d5dafa50ec3b0103ec600ed233771b62fb57e640661f28b1c76ca5` |
| `validator/Validator/Arm64/ALU.lean` | `723ce0c180c5e39aad164880e9f7633d02235bd06e285a7ae70419391becb960` |
| `validator/Validator/Arm64/Memory.lean` | `907417cc5846eeb70419af3ea38d08ee477edbeaed5de9e9d0ae7f89cd61e717` |
| `validator/Validator/Arm64/Neon.lean` | `6b9eef42846b829f829442ae8aa1d3d9474f413d2544af542a8fddea4daae0bd` |
| `validator/Validator/Arm64/Exec.lean` | `03d8a4d533df1115aa6e73ea49b24154956c0f5266ca280c617bc66f4727e7a4` |
