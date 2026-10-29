import SClean.PromotionScopeMain
import SPromote.Chunk

/-!
[inferred] The promotion chunks retain actual access classification. Inserted
copies access only the private frame; calls and returns have no data accesses.
No existing promotion theorem or module is changed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain scope through promotion's inserted save and reload instructions.
-/
namespace SClean.PromotionScopeChunk
open Validator Showcase.FragmentV1 Lower.FragmentV1 SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem copies (frame code : Addr) (taken : List Nat) (operations : List (Copy words))
    (target : FragmentV1Machine.State) :
    SPromote.AccessClass.Path frame code taken (operations.map Copy.instruction) target := by
  induction operations generalizing target with
  | nil => trivial
  | cons operation tail ih =>
    refine ⟨?_,ih _⟩
    cases operation <;> simp [Copy.instruction,Recipe.move,SPromote.AccessClass.Primitive,Lower.accesses]

theorem chunk (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (primitive : SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken
      (SPromote.Context.sourceInstruction index) source)
    (instructions : List Arm64.Instr) (shape : SPromote.Chunk.Code context index instructions) :
    SPromote.AccessClass.Path frame code SPromote.Context.proposal.taken instructions target := by
  cases shape with
  | single notCall => exact ⟨PromotionScopeMain.main frame code host context index source target bounds related notCall primitive,trivial⟩
  | call offset actual =>
    apply (SPromote.AccessClass.append frame code SPromote.Context.proposal.taken _ _ target).mpr
    refine ⟨copies _ _ _ _ _,?_,trivial⟩
    rw [SPromote.ActualMain.call index (SPromote.SuccessorBounds.source context index bounds) offset actual]
    intro event member
    contradiction
  | resume parent call actual selected =>
    rw [SPromote.InstanceReturn.main index (SPromote.SuccessorBounds.source context index bounds) actual]
    exact ⟨(by intro event member; contradiction),copies _ _ _ _ _⟩

#print axioms copies
#print axioms chunk
end SClean.PromotionScopeChunk
