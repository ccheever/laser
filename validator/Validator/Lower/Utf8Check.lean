import Validator.Lower.Utf8Theorem

/-!
[inferred] Replay the records checked by run_image.c through actual word fetches.
This is executable evidence, independent of the kernel refinement theorem.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — hardware/model cross-check.
-/
namespace Validator.Lower.Utf8Check
open Utf8Lower

def u32 (data : ByteArray) (p : Nat) : Nat :=
  data[p]!.toNat + 256*data[p+1]!.toNat + 65536*data[p+2]!.toNat + 16777216*data[p+3]!.toNat

def memory (image data : ByteArray) (p n : Nat) : Mem := fun addr =>
  let a := addr.toNat
  if 65536 ≤ a && a < 66512 then BitVec.ofNat 8 image[a-65536]!.toNat
  else if 4096 ≤ a && a < 4096+n then BitVec.ofNat 8 data[p+70+a-4096]!.toNat
  else if 4096+n ≤ a && a < 4096+n+64 then BitVec.ofNat 8 data[p+6+a-4096-n]!.toNat
  else 167

def initial (image data : ByteArray) (p n id : Nat) : Arm64.State :=
  { x := fun r => if r = 0 then 4096 else if r = 1 then BitVec.ofNat 64 n else
      if r = 30 then 131072 else BitVec.ofNat 64 (0xfedcba9800000000+id*137+r.val*1234567)
    v := fun r => BitVec.ofNat 128 (0xabcdef01020304050000000000000000+id*137+r.val*1234567)
    sp := BitVec.ofNat 64 (0xdecafbad12345670+id)
    flags := ⟨id%2 == 0,id%3 == 0,id%5 == 0,id%7 == 0⟩
    pc := 65536
    mem := memory image data p n }

def allowed (n : Nat) (i : Arm64.Instr) (s : Arm64.State) : Bool :=
  (accesses i s).all fun e => e.load && (List.range e.bytes).all fun k =>
    let a := (e.addr+BitVec.ofNat 64 k).toNat
    match i with
    | .literal .. => 65536 ≤ a && a < 66512
    | _ => 4096 ≤ a && a < 4096+n+64

def execute : Nat → Nat → Nat → Arm64.State → Option (Nat × Arm64.State)
  | fuel,n,k,s =>
    if s.pc = 131072 then some (k,s)
    else match fuel with
    | 0 => none
    | f+1 =>
      if s.pc.toNat % 4 != 0 || s.pc.toNat < 65536 || 66320 ≤ s.pc.toNat then none
      else do
        let i ← Arm64.decode (s.mem.readLE s.pc 4)
        if allowed n i s then execute f n (k+1) (Arm64.exec i s) else none

def check (imagePath replayPath : System.FilePath) : IO Unit := do
  let image ← IO.FS.readBinFile imagePath
  let data ← IO.FS.readBinFile replayPath
  if image.size != 976 || data.extract 0 8 != "U8FRAG01".toUTF8 then throw (IO.userError "bad image/replay")
  for j in [:244] do
    if BitVec.ofNat 32 (u32 image (4*j)) != words[j]! then throw (IO.userError s!"image word {j}")
  let started ← IO.monoMsNow
  let mut p := 8
  let mut cases := 0
  let mut steps := 0
  while p < data.size do
    let n := u32 data (p+1)
    if p+70+n > data.size then throw (IO.userError "truncated replay")
    let s := initial image data p n cases
    let some (k,t) := execute (stepBound ⟨4096,n⟩) n 0 s
      | throw (IO.userError s!"run/safety failure {cases}, n={n}")
    if t.x 0 != BitVec.ofNat 64 data[p+5]!.toNat || t.sp != s.sp then
      throw (IO.userError s!"result/SP mismatch {cases}, n={n}")
    for r in [19:31] do
      let reg : Fin 31 := ⟨r % 31, Nat.mod_lt r (by decide)⟩
      if t.x reg != s.x reg then throw (IO.userError s!"x{r} clobbered {cases}")
    for r in [8:16] do
      let reg : Fin 32 := ⟨r % 32, Nat.mod_lt r (by decide)⟩
      if t.v reg != s.v reg then throw (IO.userError s!"v{r} clobbered {cases}")
    cases := cases+1
    steps := steps+k
    p := p+70+n
  IO.println s!"PASS Lean words/native replay: {cases} cases; {steps} decoded steps; PC/access/ABI checks; {(← IO.monoMsNow)-started} ms"
end Validator.Lower.Utf8Check

def main (args : List String) : IO Unit := do
  let image := args[0]?.getD "utf8-fragment/raw/image.bin"
  let replay := args[1]?.getD "utf8-fragment/raw/native-replay.bin"
  Validator.Lower.Utf8Check.check image replay
