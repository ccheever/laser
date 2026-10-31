import SDscan.Split.Line.Prior.Homes
import Validator.Showcase.ClassifierProof

/-! [inferred] Derive logical cursor bounds from successful guarded byte-at
tests and the LF sentinel. This replaces an unsuccessful coarse bound proposal;
it does not itself assert that every reached scan has such a caller test.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use actual accepted bytes rather than infer cursor bounds from permission alone.
-/
namespace SDscan.Split.Line.Prior.Sentinel
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def guardedByte (memory : Mem) (source index capacity : Addr) : Byte :=
  if index.toNat < capacity.toNat then memory (source+index) else 0

theorem accepted_before_end (a : EntryInput) (memory : Mem) (index : Addr)
    (small : a.n+64 < 2^64) (padding : ∀ byte, byte < 64 → byteAt memory a.source (a.n+byte) = 10)
    (accept : Byte → Bool) (zeroRejected : accept 0 = false) (lfRejected : accept 10 = false)
    (accepted : accept (guardedByte memory a.source index (BitVec.ofNat 64 (a.n+64))) = true) : index.toNat < a.n := by
  by_cases inside : index.toNat < (BitVec.ofNat 64 (a.n+64)).toNat
  · have upper : index.toNat < a.n+64 := by
      rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] at inside
      exact inside
    by_cases before : index.toNat < a.n
    · exact before
    · have lf := padding (index.toNat-a.n) (by omega)
      have numeric : a.n+(index.toNat-a.n) = index.toNat := by omega
      rw [numeric] at lf
      have address : a.source+index = a.source+BitVec.ofNat 64 index.toNat := by
        rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
      simp only [guardedByte,inside,↓reduceIte,address] at accepted
      change accept (byteAt memory a.source index.toNat) = true at accepted
      rw [lf,lfRejected] at accepted
      contradiction
  · simp only [guardedByte,inside,↓reduceIte,zeroRejected] at accepted
    contradiction

theorem letter_before_end (a : EntryInput) (memory : Mem) (index : Addr)
    (small : a.n+64 < 2^64) (padding : ∀ byte, byte < 64 → byteAt memory a.source (a.n+byte) = 10)
    (letter : Spec.letter (guardedByte memory a.source index (BitVec.ofNat 64 (a.n+64))) = true) : index.toNat < a.n :=
  accepted_before_end a memory index small padding Spec.letter (by decide +kernel) (by decide +kernel) letter

theorem quote_before_end (a : EntryInput) (memory : Mem) (index : Addr)
    (small : a.n+64 < 2^64) (padding : ∀ byte, byte < 64 → byteAt memory a.source (a.n+byte) = 10)
    (quote : guardedByte memory a.source index (BitVec.ofNat 64 (a.n+64)) = 34) : index.toNat < a.n := by
  apply accepted_before_end a memory index small padding (fun byte => byte == 34) (by decide +kernel) (by decide +kernel)
  simp only [quote,beq_self_eq_true]

theorem next_cursor_bound (a : EntryInput) (small : a.n < 2^64) (index : Addr) (before : index.toNat < a.n) :
    (index+1).toNat ≤ a.n := by
  change (index+BitVec.ofNat 64 1).toNat ≤ a.n
  rw [Lower.add_toNat index 1 (by omega)]
  omega

theorem actual_letter_bound (run : Run 3) (trace : SourceTrace run)
    (remaining : List Arm64.Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (index : Addr)
    (accepted : Spec.letter (guardedByte source.machine.mem run.a.source index (BitVec.ofNat 64 (run.a.n+64))) = true) :
    index.toNat < run.a.n := by
  apply letter_before_end run.a source.machine.mem index (by have := run.contract.1; change run.a.n ≤ 16777214 at this; omega) _ accepted
  intro byte small
  exact history.facts.padding byte small

theorem actual_quote_next_bound (run : Run 3) (trace : SourceTrace run)
    (remaining : List Arm64.Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (index : Addr)
    (quote : guardedByte source.machine.mem run.a.source index (BitVec.ofNat 64 (run.a.n+64)) = 34) :
    (index+1).toNat ≤ run.a.n := by
  have before := quote_before_end run.a source.machine.mem index
    (by have := run.contract.1; change run.a.n ≤ 16777214 at this; omega) history.facts.padding quote
  exact next_cursor_bound run.a (by have := run.contract.1; change run.a.n ≤ 16777214 at this; omega) index before

#print axioms actual_letter_bound
#print axioms actual_quote_next_bound
end SDscan.Split.Line.Prior.Sentinel
