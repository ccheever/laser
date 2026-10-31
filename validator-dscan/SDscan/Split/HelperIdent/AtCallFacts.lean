import SDscan.Split.HelperIdent.CallFields
import SDscan.Split.HelperIdent.SourceTail
import SDscan.Split.HelperIdent.ContextFacts

/-! [inferred] Exact caller interfaces for collapsed byte-at invocations.
The checker requires only the private result home after the call and excludes
all physically clobbered scalar registers from its continuation liveness.
-- @ref LLP 0002.003#34-producers — interpret byte-at macro rows as actual call interfaces.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem at_shape (index : Nat) (called : atCall index = true) :
    ∃ off, Typing.instruction index = .branch true off ∧ Typing.branchPoint index off = 1267 := by
  unfold atCall at called
  split at called
  · rename_i off literal
    exact ⟨off,literal,by simpa only [beq_iff_eq] using called⟩
  · contradiction

theorem at_next (index : Nat) (f : Facts index) (notGate : gate index = false) (called : atCall index = true) :
    index+1 ∈ (row index).next := by
  rw [f.nextEq,next]
  simp only [notGate,called,Bool.false_eq_true,↓reduceIte,List.mem_singleton]

theorem at_live_clean (index : Nat) (f : Facts index) (called : atCall index = true) (q : Nat) (member : q ∈ (row (index+1)).live) :
    q ∉ atClobbers := by
  have post := f.atOutput
  simp only [called,↓reduceIte,Bool.and_eq_true,List.all_eq_true] at post
  have clean := post.1 q member
  intro present
  rw [List.contains_iff_mem.mpr present] at clean
  contradiction

theorem at_home_output (index : Nat) (f : Facts index) (called : atCall index = true) (offset : Nat) (member : offset ∈ (row (index+1)).homes) : offset = 2288 := by
  have post := f.atOutput
  simp only [called,↓reduceIte,Bool.and_eq_true,List.all_eq_true] at post
  simpa only [beq_iff_eq] using post.2 offset member

theorem at_home_input (index : Nat) (f : Facts index) (notGate : gate index = false) (called : atCall index = true)
    (offset : Nat) (member : offset ∈ [2224,2272,2280]) : offset ∈ (row index).homes := by
  apply f.homeUsesLive offset
  simpa only [homeUses,notGate,called,Bool.false_eq_true,↓reduceIte] using member

theorem tail_current (run : Run 0) (index : Nat) (bound : index < 4359) (code : List Instr)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target) (tail : Tail run code source) :
    Typing.At (Typing.environment run) index source := by
  cases code with
  | nil =>
    exact False.elim (Typing.host_outside run index bound (pair.sourcePC.symm.trans tail.returned))
  | cons i rest =>
    obtain ⟨point,typed,_literal,_rest⟩ := tail.typed
    have equal := Typing.coordinate_unique run.a.imageBase index point bound typed.bound (pair.sourcePC.symm.trans typed.pc)
    rw [equal]
    exact typed

#print axioms at_live_clean
end SDscan.Split.HelperIdent.Contextual
