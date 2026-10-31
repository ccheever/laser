import SDscan.Split.Quote.SourceFetch

/-! [inferred] Separate concrete PC arithmetic from source-table lookup, so
small literal snippets need not unfold the complete source instruction data.
-- @ref LLP 0002.003#34-producers — check local instructions and their locations separately.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def AtCode : List Nat → List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],[],_ => True
  | i::indices,instruction::code,state =>
    state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*i) ∧
      AtCode indices code (Word.exec instruction state)
  | _,_,_ => False

theorem atCode_source (indices : List Nat) (state : FragmentV1Machine.State) :
    AtCode indices (sourceWords indices) state ↔ SourceAt indices state := by
  induction indices generalizing state with
  | nil => rfl
  | cons i rest ih =>
    simp only [sourceWords,List.map,AtCode,SourceAt]
    exact and_congr Iff.rfl (ih (Word.exec (Dead.code i) state))

theorem atCode_located (indices : List Nat) (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (words : sourceWords indices = code) (atPC : AtCode indices code state)
    (bounds : ∀ i ∈ indices, i < 4359) : Word.Located sourceImage code state := by
  rw [←words] at atPC ⊢
  exact source_at_located indices state ((atCode_source indices state).mp atPC) bounds

#print axioms atCode_located
end SDscan.Split.Quote
