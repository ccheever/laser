import SPromote.PublicCode
import SInline.Entry

/-!
[inferred] Pair the frozen root with the inline root over the shifted image,
using equality on the actual public bytes rather than equality of memories.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport root entry across changed code placement.
-/
namespace SPromote.ShiftedRootEntry
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1 Lower.FragmentV1Alloc
open S4Shape S4Shape.V2.EntryProof SInline
set_option maxRecDepth 32768
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

private theorem no_inout (ns : List Name) : Param.inout ns ∉ LaserFragment.fn_935.params := by
  change Param.inout ns ∉ [.buffer ⟨"b","u8",false⟩,.value "n@4773",
    .buffer ⟨"toks","Token",true⟩,.value "tok_cap@4807",
    .buffer ⟨"refs","Refusal",true⟩,.buffer ⟨"levels","Level",true⟩,
    .buffer ⟨"saved","Level",true⟩]
  simp

theorem prepared_pair (frozen : RootPrepared LaserFragment.fn_935 a m c)
    (variant : RootPrepared inlineRoot (ShiftedInput.source a) n d)
    (memoryEqual : ∀ address, Public a address → m address = n address)
    (initialEqual : ∀ address, Public a address → entryInitialized lexerS3 a address =
      entryInitialized lexerS3 (ShiftedInput.source a) address) :
    Nonempty (EntryPair LaserFragment.fn_935 inlineRoot (Public a) c d) := by
  have formalNames : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
  have cellMap : CellMap LaserFragment.fn_935 c d := {
    owns := fun _ => False
    rename := id
    injective := by intros; contradiction
    callers := by intro caller member; rw [frozen.callers] at member; contradiction
    inouts := by intro ns member; exact False.elim (no_inout ns member)
    bounds := by intros; contradiction
    values := by intros; contradiction
    publicOnly := by intros; contradiction
    frozenSeparation := by intros; contradiction
    variantSeparation := by intros; contradiction }
  refine ⟨⟨frozen.ready,variant.ready,(SInline.root_params.trans S4Shape.V2.EntryProof.root_params),frozen.bindings,variant.bindings,?_,?_,?_,?_,?_,?_,cellMap,?_,?_⟩⟩
  · rw [variant.buffers]
    exact Hoare.nodup_distinct (Simulation.Boundary.entryStart_distinct_buffers
      lexerS3 a m _ (Validator.S3.entry_start a m))
  · intro caller member
    rw [variant.callers] at member
    contradiction
  · intro caller member
    rw [variant.callers] at member
    contradiction
  · intro name member
    rw [formalNames] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (frozen.inputs ("n@4773",u64 a.n) (by simp)).trans
        (variant.inputs ("n@4773",u64 a.n) (by simp [ShiftedInput.source])).symm
    · have eq : name = "tok_cap@4807" := by simpa using member
      subst name
      exact (frozen.inputs ("tok_cap@4807",u64 a.tokenCapacity) (by simp)).trans
        (variant.inputs ("tok_cap@4807",u64 a.tokenCapacity) (by simp [ShiftedInput.source])).symm
  · intro spec member
    simp only [Frame.buffer,frozen.buffers,variant.buffers]
    rfl
  · intro pool member
    simp only [Frame.buffer,frozen.buffers,variant.buffers]
    rfl
  · intro ns member
    exact False.elim (no_inout ns member)
  · intro addr visible
    exact ⟨by rw [frozen.memory,variant.memory]; exact memoryEqual addr visible,by rw [frozen.initialized,variant.initialized]; exact initialEqual addr visible⟩

#print axioms prepared_pair
end SPromote.ShiftedRootEntry
