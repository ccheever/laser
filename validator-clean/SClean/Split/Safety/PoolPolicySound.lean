import SClean.Split.Safety.PoolPolicy

/-!
[inferred] The guarded policy fold agrees with the authoritative table run.
Its site assertion therefore applies at the exact interpreted row state.
-- @ref LLP 0002.003#34-producers — consume pool-site checking through a kernel-derived prefix interface.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem policy_one (block : BlockData.Block) (item : TableFold.Row) (before after : Tables.State)
    (checked : policyAdvance block before item = some after) :
    poolPolicy (block.start+item.2) item.1 (Tables.interpret before) = true ∧
      TableFold.rowStep block before item = some after := by
  unfold policyAdvance at checked
  split at checked
  · rename_i allowed
    exact ⟨allowed,checked⟩
  · contradiction

theorem policy_agree (block : BlockData.Block) (rows : List TableFold.Row) (before after : Tables.State)
    (checked : rows.foldlM (policyAdvance block) before = some after) :
    rows.foldlM (TableFold.rowStep block) before = some after := by
  induction rows generalizing before with
  | nil => exact checked
  | cons item rest ih =>
    cases first : policyAdvance block before item with
    | none => simp only [List.foldlM_cons,first,Bind.bind,Option.bind] at checked; contradiction
    | some middle =>
      have remaining : rest.foldlM (policyAdvance block) middle = some after := by
        simpa only [List.foldlM_cons,first,Bind.bind,Option.bind] using checked
      have step := (policy_one block item before middle first).2
      simpa only [List.foldlM_cons,step,Bind.bind,Option.bind] using ih middle remaining

theorem policy_at_prefix (block : BlockData.Block) (first rest : List TableFold.Row) (item : TableFold.Row)
    (before middle after : Tables.State)
    (checked : (first++item::rest).foldlM (policyAdvance block) before = some after)
    (actual : first.foldlM (TableFold.rowStep block) before = some middle) :
    poolPolicy (block.start+item.2) item.1 (Tables.interpret middle) = true := by
  rw [List.foldlM_append] at checked
  cases firstRun : first.foldlM (policyAdvance block) before with
  | none => simp only [firstRun,Bind.bind,Option.bind] at checked; contradiction
  | some reached =>
    have reachedRun := policy_agree block first before reached firstRun
    have same := Option.some.inj (reachedRun.symm.trans actual)
    subst reached
    have tailRun : (item::rest).foldlM (policyAdvance block) middle = some after := by
      simpa only [firstRun,Bind.bind,Option.bind] using checked
    cases step : policyAdvance block middle item with
    | none => simp only [List.foldlM_cons,step,Bind.bind,Option.bind] at tailRun; contradiction
    | some next => exact (policy_one block item middle next step).1

theorem policy_unnecessary (index : Nat) (instruction : Arm64.Instr) (values : Symbolic.Pair)
    (unused : poolCandidate instruction = false) : poolPolicy index instruction values = true := by
  cases instruction with
  | memory load size rt rn address =>
    cases load <;> cases size <;> cases address <;> simp_all [poolCandidate,poolPolicy]
    all_goals
      apply Or.inl
      by_cases frame : rn = (6 : Arm64.Reg)
      · exact Or.inl frame
      · exact Or.inr (unused frame)
  | _ => rfl

theorem cleanup_pool_policy (context : CleanupBlock) (accepted : poolPolicyCheck context.number = true)
    (offset : Nat) (bound : offset < context.block.source.size) (before : Tables.State)
    (reached : tablePrefix context.block offset = some before) :
    poolPolicy (context.block.start+offset) context.block.source[offset] (Tables.interpret before) = true := by
  unfold poolPolicyCheck at accepted
  rw [context.found] at accepted
  cases needed : context.block.source.any poolCandidate with
  | false =>
    have unused := Array.any_eq_false.mp needed offset bound
    exact policy_unnecessary _ _ _ (Bool.eq_false_iff.mpr unused)
  | true =>
    simp only [needed,↓reduceIte] at accepted
    cases ran : (tableRows context.block).foldlM (policyAdvance context.block) (tableInitial context.block) with
    | none => simp only [ran,Option.isSome_none] at accepted; contradiction
    | some after =>
      rw [table_row_split context.block offset bound] at ran
      exact policy_at_prefix context.block ((tableRows context.block).take offset)
        ((tableRows context.block).drop (offset+1)) _ _ before after ran reached

end SClean.Split.Safety
