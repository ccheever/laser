import SDscan.SourceWitness

/-! [inferred] Static per-visit word checks plus safe placed execution imply
actual fetching, without asserting decoding for unvisited prefix holes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive actual decode from preserved placement at the visited PCs.
-/
namespace SDscan.Fetch
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

def sourceIndex (state : FragmentV1Machine.State) : Nat :=
  (state.machine.pc-state.entry.input.imageBase).toNat/4

def decodeCheck (image : Image) : List Arm64.Instr → FragmentV1Machine.State → Bool
  | [], _ => true
  | instruction::rest, state =>
    let index := sourceIndex state
    decide (index < image.words.length) &&
      decide (state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) &&
      decide (Arm64.decode (image.words[index]!) = some instruction) &&
      decodeCheck image rest (Word.exec instruction state)

theorem decoded_of_check (image : Image) (code : List Arm64.Instr)
    (state : FragmentV1Machine.State) (runtime : SClean.ExecutablePath.Runtime lexerS3 image state)
    (safe : Word.Safe code state) (checked : decodeCheck image code state = true) :
    Word.Decodes code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    simp only [decodeCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
    have bound := checked.1.1.1
    have pc := checked.1.1.2
    have expected := checked.1.2
    rw [getElem!_pos image.words (sourceIndex state) bound] at expected
    refine ⟨?_,ih (Word.exec instruction state) (runtime.after instruction safe.1) safe.2 checked.2⟩
    rw [pc,runtime.placed (sourceIndex state) bound]
    exact expected

#print axioms decoded_of_check
end SDscan.Fetch
