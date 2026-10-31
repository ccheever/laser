import Lz4W.Machine

/-! [observed] Executable evidence for the frozen words, not a general proof.
The total sparse memory permits a huge refused capacity without allocating it.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — concrete word evidence.
-/
namespace Lz4W.Concrete
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

instance (a : Addr) (n : Nat) (p : Addr) : Decidable (Contains a n p) := by
  unfold Contains; infer_instance

instance (a : Args) (i : Instr) (s : State) : Decidable (AccessSafe a i s) := by
  unfold AccessSafe; infer_instance

private def SafeAt (a : Args) (base ret : Addr) (s : State) : Prop :=
  s.pc ≠ ret ∧ ∃ j : Fin Image.words.length, s.pc = ptr base (4*j.val) ∧
    match Image.instructions[j.val]? with
    | none => False
    | some i => decode (s.mem.readLE s.pc 4) = some i ∧ NoForbidden i ∧ AccessSafe a i s

private theorem safeAt_iff (a : Args) (base ret : Addr) (s : State) :
    SafeAt a base ret s ↔ SafeStep a base ret s := by
  constructor
  · rintro ⟨h, j, hp, hi⟩
    cases he : Image.instructions[j.val]? with
    | none => simp [he] at hi
    | some i =>
      simp only [he] at hi
      exact ⟨h, j, hp, i, hi.1, he, hi.2⟩
  · rintro ⟨h, j, hp, i, hd, hi, hn, ha⟩
    exact ⟨h, j, hp, by simp only [hi]; exact ⟨hd, hn, ha⟩⟩

instance (a : Args) (base ret : Addr) (s : State) : Decidable (SafeStep a base ret s) :=
  by
    letI (j : Fin Image.words.length) : Decidable
        (match Image.instructions[j.val]? with
        | none => False
        | some i => decode (s.mem.readLE s.pc 4) = some i ∧ NoForbidden i ∧ AccessSafe a i s) := by
      cases Image.instructions[j.val]? <;> infer_instance
    have : Decidable (SafeAt a base ret s) := by unfold SafeAt; infer_instance
    exact decidable_of_iff (SafeAt a base ret s) (safeAt_iff a base ret s)

instance (s t : State) : Decidable (ABIFrame s t) := by
  unfold ABIFrame; infer_instance

def base : Addr := 4096
def source : Addr := 8192
def destination : Addr := 16384
def ret : Addr := 65536

def codeMem (p : Addr) : Byte :=
  let off := p.toNat - 4096
  ((Image.words[off / 4]?.getD 0) >>> (8 * (off % 4))).setWidth 8

theorem code_placed : Placed base codeMem := by
  unfold Placed
  decide +kernel

def initialMem (input : ByteArray) (p : Addr) : Byte :=
  if 4096 ≤ p.toNat ∧ p.toNat < 5096 then codeMem p
  else if 8192 ≤ p.toNat ∧ p.toNat < 8192 + input.size then
    BitVec.ofNat 8 (input[p.toNat - 8192]!.toNat)
  else BitVec.ofNat 8 (p.toNat * 37 + 91)

def args (input : ByteArray) (cap : Nat) : Args := ⟨source, input.size, destination, cap⟩

def initial (input : ByteArray) (cap : Nat) : State where
  pc := base
  x := fun r => match r.val with
    | 0 => source | 1 => BitVec.ofNat 64 input.size | 2 => destination
    | 3 => BitVec.ofNat 64 cap | 30 => ret | k => BitVec.ofNat 64 (1234567 + 113*k)
  sp := 0x9876543210
  flags := ⟨true, false, true, true⟩
  v := fun r => BitVec.ofNat 128 (987654321 + 1111*r.val)
  mem := initialMem input

theorem initial_placed (input : ByteArray) : Placed base (initial input cap).mem := by
  intro j
  rw [← code_placed j]
  apply Lower.readLE_congr
  intro k hk
  have h := Machine.contains_range base 1000 (4*j.val) 4 (by unfold NoWrap; decide)
    (by
      have hj : j.val < 250 := by simpa only [Image.size_words] using j.isLt
      omega) k hk
  have hcode : 4096 ≤ (ptr base (4*j.val) + BitVec.ofNat 64 k).toNat ∧
      (ptr base (4*j.val) + BitVec.ofNat 64 k).toNat < 5096 := by
    simpa [Contains, base, ptr] using h
  change initialMem input _ = codeMem _
  unfold initialMem
  exact ite_eq_left hcode

theorem concrete_entry (input : ByteArray) (cap : Nat)
    (hn : input.size ≤ 4096) (hc : cap ≤ Lz4Spec.maxBytes + 1) :
    Entry (args input cap) base ret (initial input cap) where
  srcNoWrap := by change 8192 + input.size < 2^64; omega
  dstNoWrap := by change 16384 + cap < 2^64; unfold Lz4Spec.maxBytes at hc; omega
  imageNoWrap := by unfold NoWrap; decide
  dataDisjoint := by
    intro p hp hq
    change 8192 ≤ p.toNat ∧ p.toNat < 8192 + input.size at hp
    change 16384 ≤ p.toNat ∧ p.toNat < 16384 + cap at hq
    omega
  outputImageDisjoint := by
    intro p hp hq
    change 16384 ≤ p.toNat ∧ p.toNat < 16384 + cap at hp
    change 4096 ≤ p.toNat ∧ p.toNat < 5096 at hq
    omega
  placed := initial_placed input
  codeAligned := by decide
  returnAligned := by decide
  returnOutside := by decide
  pc := rfl
  src := rfl
  length := rfl
  dst := rfl
  capacity := rfl
  returnAddress := rfl

theorem entry_inhabited : ∃ a base ret s, Entry a base ret s :=
  ⟨args ⟨#[0]⟩ 0, base, ret, initial ⟨#[0]⟩ 0, concrete_entry _ _ (by decide) (by decide)⟩

structure Trace where
  steps : Nat
  beforeRet : State
  visited : List Nat

/-- [observed] Every reached state decides the actual SafeStep and AccessSafe. -/
def trace (a : Args) : Nat → State → List Nat → Except String Trace
  | 0, _, _ => .error "stepBound exhausted"
  | fuel+1, s, visited => do
    let word := (s.pc.toNat - base.toNat) / 4
    let visited := word :: visited
    unless decide (SafeStep a base ret s) do
      throw s!"unsafe step at word {word}"
    let some i := decode (s.mem.readLE s.pc 4) | throw s!"decode at {word}"
    unless decide (AccessSafe a i s) do throw s!"access at {word}"
    if i == .branchReg 30 true then
      unless s.x 30 == ret do throw "RET register"
      return ⟨1, s, visited⟩
    let some t := step s | throw "step failed"
    let rest ← trace a fuel t visited
    return { rest with steps := rest.steps + 1 }

private def sentinels (a : Args) : List Addr :=
  [a.src, a.dst].zip [a.n, a.cap] |>.flatMap fun (start, size) =>
    (List.range 64).flatMap fun j => [start - BitVec.ofNat 64 (j+1), ptr start (size+j)]

structure Case where
  name : String
  input : ByteArray
  cap : Nat
  required : List Nat := []

/-- [observed] Uses Arm64.run itself for the final state; the trace checks every prefix.
Sentinels sample all 64 bytes immediately before and after BOTH exact buffers. -/
def check (c : Case) : Except String (Nat × List Nat) := do
  let a := args c.input c.cap
  let s := initial c.input c.cap
  unless bytes s.mem a.src a.n == c.input do throw "entry source snapshot"
  let tr ← trace a (stepBound a) s []
  unless tr.steps ≤ stepBound a do throw "bound"
  let some t := run tr.steps s | throw "Arm64.run failed"
  unless t.pc == ret do throw "return PC"
  unless t.pc == (exec (.branchReg 30 true) tr.beforeRet).pc do throw "last RET"
  let answer := Lz4Spec.decode (bytes s.mem a.src a.n) a.cap
  unless t.x 0 == (resultWord answer).setWidth 64 do
    throw s!"x0={t.x 0}, expected {(resultWord answer).setWidth 64}"
  match answer with
  | none => pure ()
  | some out =>
    unless out.size ≤ a.cap && bytes t.mem a.dst out.size == out do throw "output bytes"
  unless (sentinels a).all (fun p => t.mem p == s.mem p) do throw "sentinel bytes"
  unless decide (ABIFrame s t) do throw "ABI frame"
  unless c.required.all (fun w => tr.visited.contains w) do
    throw s!"missing required words {c.required}; visited {tr.visited.reverse}"
  return (tr.steps, tr.visited.reverse)

/-- [observed] Encode a single match followed by final literals. -/
def lengthExtra (n : Nat) : List UInt8 :=
  List.replicate (n / 255) 255 ++ [UInt8.ofNat (n % 255)]

def matchBlock (off len final : Nat) : ByteArray := Id.run do
  let mut b := [UInt8.ofNat (16 * min 15 off + min 15 (len-4))]
  if 15 ≤ off then b := b ++ lengthExtra (off-15)
  b := b ++ (List.range off).map (fun j => UInt8.ofNat (65 + j % 23))
  b := b ++ [UInt8.ofNat off, UInt8.ofNat (off / 256)]
  if 19 ≤ len then b := b ++ lengthExtra (len-19)
  b := b ++ [UInt8.ofNat (16 * min 15 final)]
  if 15 ≤ final then b := b ++ lengthExtra (final-15)
  b := b ++ (List.range final).map (fun j => UInt8.ofNat (97 + j % 23))
  return ⟨b.toArray⟩

/-- [observed] A previous sequence supplies enough history for shortcut
matches at offsets 15–17 while the new token has zero literals. -/
def shortcutBlock (off : Nat) : ByteArray :=
  let first := matchBlock 32 20 0
  first.extract 0 (first.size-1) ++
    ⟨#[0x0e, UInt8.ofNat off, 0, 0xf0, 25] ++
      Array.ofFn (fun j : Fin 40 => UInt8.ofNat (97 + j.val % 23))⟩

def sanity : ByteArray := ⟨#[0x1f, 0x78, 1, 0, 0, 0x50, 0x61, 0x62, 0x63, 0x64, 0x65]⟩

def cases : List Case :=
  [⟨"sanity cap24", sanity, 24, []⟩,
   ⟨"sanity cap25", sanity, 25, []⟩,
   ⟨"sanity cap100", sanity, 100, []⟩,
   ⟨"four final cap24", ⟨#[0x1f, 0x78, 1, 0, 0, 0x40, 0x61, 0x62, 0x63, 0x64]⟩, 24, []⟩,
   ⟨"four final cap25", ⟨#[0x1f, 0x78, 1, 0, 0, 0x40, 0x61, 0x62, 0x63, 0x64]⟩, 25, []⟩,
   ⟨"four final cap100", ⟨#[0x1f, 0x78, 1, 0, 0, 0x40, 0x61, 0x62, 0x63, 0x64]⟩, 100, []⟩,
   ⟨"zero offset", ⟨#[0x14, 0, 0, 0, 0x50, 0x61, 0x62, 0x63, 0x64, 0x65]⟩, 14, []⟩,
   ⟨"00 cap0", ⟨#[0]⟩, 0, [247]⟩,
   ⟨"0f cap1", ⟨#[15]⟩, 1, [236]⟩,
   ⟨"oversize cap", ⟨#[0]⟩, Lz4Spec.maxBytes+1, [4,234,235]⟩,
   ⟨"long match", matchBlock 31 600 40, 800, [127,145,147]⟩,
   ⟨"near capacity tail", matchBlock 17 42 5, 64, [210,220,227]⟩] ++
  (List.range 31).map (fun j =>
    let off := j+1
    ⟨s!"offset {off}", matchBlock off 18 40, off+18+40+64,
      if off < 15 then (if 8 ≤ off then [26,44,46,48] else [26,152]) else [77,78]⟩) ++
  (List.range 16).map (fun j =>
    let off := j+16
    ⟨s!"sequential wide offset {off}", matchBlock off 65 40, off+65+40+64, [145,147]⟩) ++
  (List.range 10).map (fun j =>
    let off := j+8
    ⟨s!"shortcut offset {off}", shortcutBlock off, 174, [26,44,46,48]⟩)

theorem cases_bounds : cases.all (fun c => decide
    (c.input.size ≤ 4096 ∧ c.cap ≤ Lz4Spec.maxBytes + 1)) = true := by decide +kernel

theorem cases_entry (c : Case) (hc : c ∈ cases) :
    Entry (args c.input c.cap) base ret (initial c.input c.cap) := by
  have h := of_decide_eq_true (List.all_eq_true.mp cases_bounds c hc)
  exact concrete_entry c.input c.cap h.1 h.2

/-- [observed] Small machine cases checked by the kernel, independently of #eval. -/
theorem empty_machine :
    (run 12 (initial ⟨#[0]⟩ 0)).map (fun s => (s.pc, s.x 0)) = some (ret, 0) := by
  decide +kernel

theorem empty_checked :
    (check ⟨"kernel empty", ⟨#[0]⟩, 0, [247]⟩).toOption.isSome = true := by
  decide +kernel

theorem oversize_machine :
    (run 7 (initial ⟨#[0]⟩ (Lz4Spec.maxBytes+1))).map (fun s => (s.pc, s.x 0)) =
      some (ret, 0x00000000ffffffff) := by decide +kernel

/-- [observed] Sol High's pre-fix endCheck state. Its old LoopInv facts are
spelled out in SPLIT.md; the new guard rejects pos=0 with n=1. -/
def endWitness : State :=
  let s := initial ⟨#[0x10]⟩ 1
  { s with pc := ptr base (4*236), x := fun r => match r.val with
    | 0 => source | 1 => ptr source 1 | 2 => destination | 3 => ptr destination 1
    | 4 | 5 | 17 => destination | 7 => 0 | 16 => source | _ => s.x r }

theorem old_end_machine :
    (run 4 endWitness).map (fun s => (s.pc, s.x 0)) = some (ret, 0) := by
  decide +kernel

theorem old_end_abstract :
    Abstract.resume ⟨#[0x10]⟩ 1 ⟨0, ByteArray.empty, none, .endCheck 0⟩ = none ∧
      Abstract.run ⟨#[0x10]⟩ 1 = none := by decide +kernel

/-- [observed] The abstract literal-copy transition can only create an
endCheck at the end of input. All physical incoming paths use the same guard. -/
theorem literalCopy_end_pos (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (token len final : Nat) (hp : a.phase = .literalCopy token len)
    (he : (Abstract.step src cap a).phase = .endCheck final) :
    (Abstract.step src cap a).pos = src.size := by
  by_cases hs : a.pos + len > src.size
  · simp only [Abstract.step, hp, hs, ↓reduceIte, reduceCtorEq] at he
  · by_cases hc : a.out.size + (src.extract a.pos (a.pos+len)).size > cap
    · simp only [Abstract.step, hp, hs, hc, ↓reduceIte, reduceCtorEq] at he
    · by_cases hpos : a.pos + len = src.size
      · simpa only [Abstract.step, hp, hs, hc, ↓reduceIte] using hpos
      · simp only [Abstract.step, hp, hs, hc, hpos, ↓reduceIte, reduceCtorEq] at he

/-- [observed] A failing case throws, so #eval cannot print a silent PASS. -/
def main : IO Unit := do
  let mut failures := 0
  for c in cases do
    match check c with
    | .ok (k, visited) => IO.println s!"PASS {c.name}: {k} steps; {visited.eraseDups.length} distinct words"
    | .error why =>
      failures := failures + 1
      IO.println s!"FINDING {c.name}: {why}"
  if failures > 0 then throw (IO.userError s!"{failures} concrete word checks failed")
  IO.println s!"PASS all {cases.length} concrete word checks (executable evidence)"

#eval main
#print axioms entry_inhabited
#print axioms concrete_entry
#print axioms cases_entry
#print axioms empty_machine
#print axioms empty_checked
#print axioms oversize_machine
#print axioms old_end_machine
#print axioms old_end_abstract
end Lz4W.Concrete
