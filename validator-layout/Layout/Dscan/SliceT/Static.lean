import Layout.Dscan.TypingChecks
import SDscan.WordTransport

/-! [observed] Chunk-based kernel certificates for the frozen T checks and
exact history transfers. The additional transfer check keeps x1 data until
ADR actually executes; no join coerces the recorded environment.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — check the exact final image through its chunk getter.
-/
namespace Layout.Dscan.SliceT
open Validator Arm64 Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def poolEnv : AddressUse.Env := set entryEnv 1 .pool

def continuationCheck (word : Nat) (i : Instr) : Bool :=
  match i with
  | .branch true _ => decide (word+1 ≠ 2338 ∧ word+1 ≠ 2339 ∧ word+1 ≠ 2340)
  | _ => true

def adrCheck (word : Nat) (i : Instr) : Bool :=
  match i with
  | .adr page rd off => decide (word = 2337 ∧ page = false ∧ rd = 1 ∧ off = 14760)
  | _ => true

def baseCheck (word : Nat) (i : Instr) : Bool :=
  siteCheck entryEnv i && sameEnv (siteAfter entryEnv i)
    (if word = 2337 then poolEnv else entryEnv)

def wordCheck (word : Nat) : Bool :=
  let raw := SDscan.WordTransport.wordAt 4 word
  match decode raw with
  | none => true
  | some i =>
    TypingChecks.localCheck (raw,word) && adrCheck word i &&
    TypingChecks.predecessorCheck (raw,word) && continuationCheck word i &&
    TypingChecks.linkWriteCheck i && baseCheck word i

def chunkCheck (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => wordCheck (64*chunk+offset)


theorem chunks_checked (chunk : Nat) (bound : chunk < 70) : chunkCheck chunk = true := by
  match chunk with
  | 0 => decide +kernel
  | 1 => decide +kernel
  | 2 => decide +kernel
  | 3 => decide +kernel
  | 4 => decide +kernel
  | 5 => decide +kernel
  | 6 => decide +kernel
  | 7 => decide +kernel
  | 8 => decide +kernel
  | 9 => decide +kernel
  | 10 => decide +kernel
  | 11 => decide +kernel
  | 12 => decide +kernel
  | 13 => decide +kernel
  | 14 => decide +kernel
  | 15 => decide +kernel
  | 16 => decide +kernel
  | 17 => decide +kernel
  | 18 => decide +kernel
  | 19 => decide +kernel
  | 20 => decide +kernel
  | 21 => decide +kernel
  | 22 => decide +kernel
  | 23 => decide +kernel
  | 24 => decide +kernel
  | 25 => decide +kernel
  | 26 => decide +kernel
  | 27 => decide +kernel
  | 28 => decide +kernel
  | 29 => decide +kernel
  | 30 => decide +kernel
  | 31 => decide +kernel
  | 32 => decide +kernel
  | 33 => decide +kernel
  | 34 => decide +kernel
  | 35 => decide +kernel
  | 36 => decide +kernel
  | 37 => decide +kernel
  | 38 => decide +kernel
  | 39 => decide +kernel
  | 40 => decide +kernel
  | 41 => decide +kernel
  | 42 => decide +kernel
  | 43 => decide +kernel
  | 44 => decide +kernel
  | 45 => decide +kernel
  | 46 => decide +kernel
  | 47 => decide +kernel
  | 48 => decide +kernel
  | 49 => decide +kernel
  | 50 => decide +kernel
  | 51 => decide +kernel
  | 52 => decide +kernel
  | 53 => decide +kernel
  | 54 => decide +kernel
  | 55 => decide +kernel
  | 56 => decide +kernel
  | 57 => decide +kernel
  | 58 => decide +kernel
  | 59 => decide +kernel
  | 60 => decide +kernel
  | 61 => decide +kernel
  | 62 => decide +kernel
  | 63 => decide +kernel
  | 64 => decide +kernel
  | 65 => decide +kernel
  | 66 => decide +kernel
  | 67 => decide +kernel
  | 68 => decide +kernel
  | 69 => decide +kernel
  | n+70 => omega

theorem checked (word : Nat) (bound : word < 4423) : wordCheck word = true := by
  have whole := List.all_eq_true.mp (chunks_checked (word/64) (by omega)) (word%64)
    (by simp; omega)
  have arith : 64*(word/64)+word%64 = word := by omega
  simpa only [arith] using whole

theorem base_checked (word : Nat) (bound : word < 4423) (i : Instr)
    (decoded : decode (SDscan.WordTransport.wordAt 4 word) = some i) :
    siteCheck entryEnv i = true ∧ siteAfter entryEnv i =
      (if word = 2337 then poolEnv else entryEnv) := by
  have checks := checked word bound
  simp only [wordCheck, decoded, Bool.and_eq_true] at checks
  have base := checks.2
  exact ⟨(Bool.and_eq_true_iff.mp base).1,
    sameEnv_sound _ _ (Bool.and_eq_true_iff.mp base).2⟩

theorem adr_pin : decode (SDscan.WordTransport.wordAt 4 2337) =
    some (.adr false 1 14760) := by decide +kernel

theorem load_pin : decode (SDscan.WordTransport.wordAt 4 2338) =
    some (.memory true .b 10 1 (.reg 9 .uxtx 0)) := by decide +kernel

theorem jump_pin : decode (SDscan.WordTransport.wordAt 4 2339) =
    some (.branch false 4) := by decide +kernel

theorem reset_pin : decode (SDscan.WordTransport.wordAt 4 2340) =
    some (.moveWide .x64 .movz 1 48 0) := by decide +kernel

#print axioms checked
#print axioms base_checked
end Layout.Dscan.SliceT
