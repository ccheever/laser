import SClean.Split.Safety.CleanupOrdinarySafety

/-!
[inferred] Ordinary scalar and private-word operations preserve the checked
saved-link origin domain. Private stores use actual aligned-slot separation.
-- @ref LLP 0002.003#34-producers — keep relocated return provenance while executing data rows.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Links.proposal

theorem ordinary_word_definition (load : Bool) (destination : Arm64.Reg) (offset : Addr) :
    Links.ordinary (.memory load .x destination 6 (.offset offset)) =
      (destination.toNat != 30 && !Links.proposal.links.contains offset.toNat) := by
  cases load <;> rfl

theorem ordinary_word_form (load : Bool) (destination : Fin 31) (slot : Fin 3238)
    (checked : Links.ordinary (.memory load .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true) :
    destination.val ≠ 30 ∧ 8*slot.val ∉ SPromote.Context.links := by
  have numeric : (BitVec.ofNat 64 (8*slot.val)).toNat = 8*slot.val := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have := slot.isLt; omega)]
  have form : destination.val ≠ 30 ∧ Links.proposal.links.contains (8*slot.val) = false := by
    rw [ordinary_word_definition,Recipe.reg_toNat,numeric] at checked
    simpa only [Bool.and_eq_true,bne_iff_ne,Bool.not_eq_true'] using checked
  refine ⟨form.1,?_⟩
  intro member
  have present := List.contains_iff_mem.mpr (show 8*slot.val ∈ Links.proposal.links by rw [ClassifiedOrigins.link_offsets]; exact member)
  rw [form.2] at present
  contradiction

theorem ordinary_pure_effects (instruction : Arm64.Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (checked : Links.ordinary instruction = true) :
    ∃ effects, SPromote.Static.effects instruction = some effects ∧ 30 ∉ effects.definitions := by
  have existsEffects : ∃ effects, SPromote.Static.effects instruction = some effects := by
    cases instruction <;> simp only [SPromote.PureSound.supported] at eligible
    all_goals first | contradiction | exact ⟨_,rfl⟩
  obtain ⟨effects,found⟩ := existsEffects
  refine ⟨effects,found,?_⟩
  have absent : effects.definitions.contains 30 = false := by
    cases instruction <;> simp only [SPromote.PureSound.supported] at eligible
    all_goals first
      | contradiction
      | exact (show effects.uses.contains 30 = false ∧ effects.definitions.contains 30 = false from
          by simpa only [Links.ordinary,found,Bool.and_eq_true,Bool.not_eq_true'] using checked).2
  intro member
  have present := List.contains_iff_mem.mpr member
  rw [absent] at present
  contradiction

theorem cleanup_ordinary_origin_frame (values : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source : Arm64.State) (instruction : Arm64.Instr)
    (kind : OrdinaryKind instruction) (ordinary : Links.ordinary instruction = true)
    (frameBase : source.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (domain : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds values frame facts source) :
    LinksSound.Holds values frame facts (Arm64.exec instruction source) := by
  cases kind with
  | pure eligible =>
    obtain ⟨effects,found,nonlink⟩ := ordinary_pure_effects instruction eligible ordinary
    exact SPromote.OriginMachine.pure_unchanged values frame facts instruction effects source eligible found nonlink domain holds
  | word load destination slot actual =>
    rw [actual] at ordinary ⊢
    have form := ordinary_word_form load destination slot ordinary
    cases load with
    | true => exact SPromote.OriginMemory.load values frame facts source .x destination 6 _ (by decide) form.1 domain holds
    | false =>
      apply SPromote.OriginMemory.store values frame facts source .x destination 6 _ (by decide) domain ?_ holds
      rw [frameBase]
      exact SPromote.Scope.direct_slot frame 3238 SPromote.Context.links nowrap
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot form.2

end SClean.Split.Safety
