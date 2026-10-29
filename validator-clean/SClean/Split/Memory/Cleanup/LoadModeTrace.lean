import SClean.Split.Memory.Cleanup.LoadMode
import SClean.TableFold

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Successful guarded checker execution agrees with the authoritative
table fold, and exposes the extra read check at each actual prefix state.
Thus the read certificate does not concern a separate or invented table run.
-- @ref LLP 0002.003#34-producers — bind borrowed-read evidence to the exact symbolic execution consumed by machine row semantics.
-/
namespace SClean.Split.Memory.Cleanup.LoadModeTrace
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
open SClean.Split.Memory.Cleanup

def advance (block : BlockData.Block) (demand : Array TargetDemand.Row)
    (before : Tables.State) (item : TableFold.Row) : Option Tables.State := do
  let values := Tables.interpret before
  let next := block.target[item.2]?.getD none
  if LoadMode.row (block.start+item.2) item.1 next (demand[item.2]?.getD default).out values then
    let result ← Symbolic.step (block.start+item.2) (block.afters[item.2]?.getD []) item.1 next values
    return Tables.reify (Tables.keys block) result
  else none

theorem one (block : BlockData.Block) (demand : Array TargetDemand.Row) (item : TableFold.Row)
    (before after : Tables.State) (checked : advance block demand before item = some after) :
    LoadMode.row (block.start+item.2) item.1 (block.target[item.2]?.getD none)
      (demand[item.2]?.getD default).out (Tables.interpret before) = true ∧
    TableFold.rowStep block before item = some after := by
  unfold advance at checked
  dsimp only at checked
  split at checked
  · rename_i allowed
    exact ⟨allowed,checked⟩
  · contradiction

theorem agree (block : BlockData.Block) (demand : Array TargetDemand.Row)
    (rows : List TableFold.Row) (before after : Tables.State)
    (checked : rows.foldlM (advance block demand) before = some after) :
    rows.foldlM (TableFold.rowStep block) before = some after := by
  induction rows generalizing before with
  | nil => exact checked
  | cons item rest ih =>
    cases first : advance block demand before item with
    | none => simp only [List.foldlM_cons,first,Bind.bind,Option.bind] at checked; contradiction
    | some middle =>
      have remaining : rest.foldlM (advance block demand) middle = some after := by
        simpa only [List.foldlM_cons,first,Bind.bind,Option.bind] using checked
      have step := (one block demand item before middle first).2
      simpa only [List.foldlM_cons,step,Bind.bind,Option.bind] using ih middle remaining

theorem at_prefix (block : BlockData.Block) (demand : Array TargetDemand.Row)
    (first rest : List TableFold.Row) (item : TableFold.Row) (before middle after : Tables.State)
    (checked : (first++item::rest).foldlM (advance block demand) before = some after)
    (actual : first.foldlM (TableFold.rowStep block) before = some middle) :
    LoadMode.row (block.start+item.2) item.1 (block.target[item.2]?.getD none)
      (demand[item.2]?.getD default).out (Tables.interpret middle) = true := by
  rw [List.foldlM_append] at checked
  cases prefixRun : first.foldlM (advance block demand) before with
  | none => simp only [prefixRun,Bind.bind,Option.bind] at checked; contradiction
  | some reached =>
    have reachedRun := agree block demand first before reached prefixRun
    have same := Option.some.inj (reachedRun.symm.trans actual)
    subst reached
    have tailRun : (item::rest).foldlM (advance block demand) middle = some after := by
      simpa only [prefixRun,Bind.bind,Option.bind] using checked
    cases step : advance block demand middle item with
    | none => simp only [List.foldlM_cons,step,Bind.bind,Option.bind] at tailRun; contradiction
    | some next => exact (one block demand item middle next step).1

theorem unnecessary (index : Nat) (instruction : Arm64.Instr) (next : Option Arm64.Instr)
    (out : List Nat) (values : Symbolic.Pair) (unused : LoadMode.candidate instruction = false) :
    LoadMode.row index instruction next out values = true := by
  cases instruction with
  | memory load size rt rn address =>
    cases load <;> cases size <;> cases address <;> cases next <;>
      simp_all [LoadMode.candidate,LoadMode.row]
  | _ => cases next <;> rfl

theorem checked_prefix (index : Nat) (block : BlockData.Block) (demand : Array TargetDemand.Row)
    (blockFound : BlockData.blocks[index]? = some block) (demandFound : TargetDemand.proposal[index]? = some demand)
    (accepted : LoadMode.check index = true)
    (offset : Nat) (bound : offset < block.source.size) (first rest : List TableFold.Row)
    (splitRows : block.source.zipIdx.toList = first++(block.source[offset],offset)::rest)
    (middle : Tables.State)
    (actual : first.foldlM (TableFold.rowStep block)
      (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) = some middle) :
    LoadMode.row (block.start+offset) block.source[offset] (block.target[offset]?.getD none)
      (demand[offset]?.getD default).out (Tables.interpret middle) = true := by
  unfold LoadMode.check at accepted
  rw [blockFound,demandFound] at accepted
  cases needed : block.source.any LoadMode.candidate with
  | false =>
    have absent := Array.any_eq_false.mp needed offset bound
    apply unnecessary _ _ _ _ _
    exact Bool.eq_false_iff.mpr absent
  | true =>
    simp only [needed,↓reduceIte] at accepted
    cases ran : LoadMode.execute block demand with
    | none => simp only [ran,Option.isSome_none] at accepted; contradiction
    | some after =>
      have whole : block.source.zipIdx.toList.foldlM (advance block demand)
          (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) = some after := by
        rw [Array.foldlM_toList]
        exact ran
      rw [splitRows] at whole
      exact at_prefix block demand first rest _ _ middle after whole actual

#print axioms agree
#print axioms at_prefix
#print axioms checked_prefix
end SClean.Split.Memory.Cleanup.LoadModeTrace
