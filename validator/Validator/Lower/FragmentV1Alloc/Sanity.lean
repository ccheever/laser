import Validator.Lower.FragmentV1Alloc.Compiler
import Lean

/-!+[inferred] Differential executable evidence, separate from the simulation theorem.
The model executes the actual encoded words, including ingress, calls and egress.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compare actual model results with the IR interpreter.
-/
namespace Validator.Lower.FragmentV1Alloc.Sanity
open Showcase.FragmentV1 Lower.FragmentV1

set_option maxRecDepth 16384

def returnPC : Addr := 0xf0000000

def input (image : Image) (bytes : Array Byte) : EntryInput := {
  source := 0x200000, tokens := 0x300000, refusals := 0x400000,
  scratch := 0x500000, frames := 0x600000,
  n := bytes.size, tokenCapacity := 2*bytes.size+1,
  imageBase := 0x100000, imageBytes := 4*image.words.length,
  pools := image.poolOffsets.map fun p => ⟨p.name, 0x100000 + BitVec.ofNat 64 p.offset⟩ }

def memory (image : Image) (bytes : Array Byte) : Mem :=
  let words := image.words.toArray
  let a := input image bytes
  fun address =>
    let offset := (address-a.imageBase).toNat
    let sourceOffset := (address-a.source).toNat
    if offset < 4*words.size then
      (words[offset/4]! >>> (8*(offset%4))).setWidth 8
    else if sourceOffset < bytes.size then bytes[sourceOffset]!
    else if sourceOffset < bytes.size+64 then 10
    else BitVec.ofNat 8 (address.toNat % 251)

def initial (image : Image) (bytes : Array Byte) : Arm64.State :=
  let a := input image bytes
  { pc := a.imageBase + BitVec.ofNat 64 image.entryOffset,
    mem := memory image bytes, sp := 0x800000,
    x := fun r => match r.val with
      | 0 => a.source | 1 => BitVec.ofNat 64 a.n | 2 => a.tokens
      | 3 => BitVec.ofNat 64 a.tokenCapacity | 4 => a.refusals
      | 5 => a.scratch | 6 => a.frames | 30 => returnPC
      | k => BitVec.ofNat 64 (1234567+100*k),
    v := fun r => BitVec.ofNat 128 (17*r.val+123) }

def returnRun : Nat → Arm64.State → Except String (Nat × Arm64.State)
  | 0, s => .error s!"machine fuel exhausted at pc={s.pc.toNat}"
  | k+1, s =>
    if s.pc == returnPC then .ok (0, s) else
    match Arm64.run 1 s with
    | none => .error s!"model decode failure at pc={s.pc.toNat}"
    | some next => do
      let (n, final) ← returnRun k next
      return (n+1, final)

theorem returnRun_sound (bound : Nat) (s final : Arm64.State) (fuel : Nat)
    (h : returnRun bound s = .ok (fuel, final)) : Arm64.run fuel s = some final := by
  induction bound generalizing s fuel with
  | zero => cases h
  | succ bound ih =>
    unfold returnRun at h
    split at h
    · cases h; rfl
    · cases hs : Arm64.run 1 s with
      | none => simp [hs] at h
      | some next =>
        cases hn : returnRun bound next with
        | error e => simp [hs, hn, bind, Except.bind] at h
        | ok result =>
          rcases result with ⟨n, result⟩
          simp only [hs, hn, bind, pure, Except.bind, Except.pure] at h
          cases h
          have step : Arm64.step s = some next := by simpa [Arm64.run] using hs
          simpa [Arm64.run, step] using ih next n hn

def checkOne (image : Image) (text : String) : IO Unit := do
  let bytes := text.toUTF8.data.map (fun b => BitVec.ofNat 8 b.toNat)
  let a := input image bytes
  let raw := initial image bytes
  IO.eprintln s!"checking {repr text}: IR"
  let ir ← match entryStart lexerS3 a raw.mem with
    | .error e => throw (IO.userError e)
    | .ok c => pure (run lexerS3 200000 c)
  let expected ← match observeResult a ir with
    | none => throw (IO.userError s!"IR did not return on {repr text}: {repr ir.outcome}")
    | some observation => pure observation
  IO.eprintln s!"checking {repr text}: Arm64"
  let (fuel, final) ← match returnRun 20000 raw with
    | .error e => throw (IO.userError s!"{repr text}: {e}")
    | .ok result => pure result
  let actual := Showcase.FragmentV1.observe a final.mem
    (final.x 0).toNat (final.x 1).toNat (final.x 2).toNat
  unless actual == expected do
    throw (IO.userError s!"DIVERGENCE {repr text}: IR={repr expected}; Arm64={repr actual}")
  unless (List.range expected.ntok).all (fun i =>
      readToken final.mem a.tokens i == readToken ir.config.state.mem a.tokens i) do
    throw (IO.userError s!"token-record divergence: {repr text}")
  unless final.pc == returnPC && final.sp == raw.sp && final.x 6 == raw.x 6 &&
      final.x 30 == raw.x 30 &&
      (List.finRange 12).all (fun j => final.x ⟨18+j.val, by omega⟩ == raw.x ⟨18+j.val, by omega⟩) &&
      (List.finRange 8).all (fun j => final.v ⟨8+j.val, by omega⟩ == raw.v ⟨8+j.val, by omega⟩) do
    throw (IO.userError s!"ABI divergence: {repr text}")
  IO.eprintln s!"PASS {repr text}: x0/x1/x2={actual.ntok}/{actual.nref}/{actual.consumed}; {fuel} model steps; token records and ABI agree"

def tests : IO Unit := do
  let image ← match compiler.compile lexerS3 with
    | .error e => throw (IO.userError s!"compile failed: {repr e}")
    | .ok image => pure image
  for text in ["", "a", "1"] do
    checkOne image text

#print axioms returnRun_sound
end Validator.Lower.FragmentV1Alloc.Sanity

def main : IO Unit := Validator.Lower.FragmentV1Alloc.Sanity.tests
