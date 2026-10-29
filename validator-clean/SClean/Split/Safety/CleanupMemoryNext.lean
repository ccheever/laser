import SClean.Split.Safety.CleanupRowAssemble

/-!
[inferred] Indirect data memory does not create return tags. Once actual
stores have protected the saved-link words, the checked edge carries the
current origin facts to the sequential successor.
-- @ref LLP 0002.003#34-producers — compose real data-memory origin framing with local control alignment.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.point Position.kept Demand.proposal Links.proposal

theorem memory_lookup_after (facts : Links.Facts) (row : Demand.Row) (load : Bool) (size : Arm64.Size)
    (input base : Fin 31) (offset : Addr) (ordinary : input.val ≠ 30) (q : Nat) :
    Links.after facts row (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) q = SPromote.Abstract.lookup q facts.known := by
  rw [LinksSound.after]
  exact SPromote.OriginMemory.after facts (LinksSound.row row) load size input base offset ordinary q

theorem cleanup_memory_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (actual : Position.source node.index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (ordinary : input.val ≠ 30)
    (targetLinear : ∀ candidate ∈ (targetOption node.index).toList, Recipe.sequential candidate = true)
    (left : LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames node.facts
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source).machine)
    (right : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames node.facts
      (execOptional (targetOption node.index) target).machine)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex
        (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
        (execOptional (targetOption node.index) target) := by
  have linear : Recipe.sequential (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) = true := rfl
  have positions := cleanup_sequential_pc run node nextIndex source target control _ actual linear targetLinear nextBound nextPC
  have member : (node.context,nextIndex) ∈ node.row.successors := by
    rw [cleanup_sequential_successors node _ actual linear,positions.1]
    exact List.mem_cons_self
  exact ⟨member,cleanup_unchanged_origin_edge run node source target control _ _ actual
    (memory_lookup_after node.facts node.row load size input base offset ordinary) node.context nextIndex member left right nextPC positions.2⟩

end SClean.Split.Safety
