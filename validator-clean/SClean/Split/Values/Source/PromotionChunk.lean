import SClean.Split.Values.Source.PromotionReads
import SPromote.Chunk

/-!
[inferred] Inserted promotion copies only read private words. The original
main instruction retains the stronger read origin proved in PromotionReads.
-- @ref LLP 0002.003#34-producers — carry read origins through actual promotion chunks.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1
open SPromote SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem promotion_copies (frame code : Addr) (operations : List (Copy words)) (target : FragmentV1Machine.State) :
    ReadPath frame code 19984 (operations.map Copy.instruction) target := by
  induction operations generalizing target with
  | nil => trivial
  | cons operation tail ih =>
    refine ⟨?_,ih _⟩
    cases operation <;> simp [Copy.instruction,Recipe.move,ReadPrimitive]

theorem promotion_chunk (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (facts : SPromote.Pointers.Facts) (pointers : SPromote.Pointers.Holds frame facts source.machine)
    (borrowed : SPromote.Pointers.borrowedCheck facts (SPromote.Context.sourceInstruction index) = true)
    (publicBytes : PublicScope.Primitive frame code (SPromote.Context.sourceInstruction index) source)
    (instructions : List Arm64.Instr) (shape : SPromote.Chunk.Code context index instructions) :
    ReadPath frame code 19984 instructions target := by
  cases shape with
  | single notCall => exact ⟨promotion_main frame code host context index source target bounds related facts pointers borrowed notCall publicBytes,trivial⟩
  | call offset actual =>
    apply (read_path_append frame code 19984 _ _ target).mpr
    refine ⟨promotion_copies _ _ _ _,?_,trivial⟩
    rw [SPromote.ActualMain.call index (SPromote.SuccessorBounds.source context index bounds) offset actual]
    trivial
  | resume parent call actual selected =>
    rw [SPromote.InstanceReturn.main index (SPromote.SuccessorBounds.source context index bounds) actual]
    exact ⟨trivial,promotion_copies _ _ _ _⟩

#print axioms promotion_chunk
end SClean.Split.Values.Source
