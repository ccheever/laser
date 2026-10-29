import STune.Split.Values.ReplayChecks

/-!
[inferred] The guarded finite replay and the raw symbolic prefix describe the
same successful calculation. Freshness facts come from that exact prefix.
-- @ref LLP 0002.003#34-producers — bind machine interpretation to checked block prefixes.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal Certificate.source Certificate.selected

theorem checked_one (block : Block) (values next : Symbolic.Pair) (offset : Nat)
    (checked : checkedStep block values offset = some next) :
    freshValues (block.start+offset) values.source = true ∧
    freshValues (block.start+offset) values.target = true ∧ extraSite (block.start+offset) = true ∧
    Symbolic.step (block.start+offset) values = some next := by
  unfold checkedStep at checked
  split at checked
  · rename_i accepted
    simp only [prerequisites,Bool.and_eq_true] at accepted
    rcases accepted with ⟨⟨⟨⟨⟨left,right⟩,site⟩,_guard⟩,_flow⟩,_links⟩
    exact ⟨left,right,site,checked⟩
  · contradiction

theorem checked_semantics (block : Block) (values next : Symbolic.Pair) (offset : Nat)
    (checked : checkedStep block values offset = some next) :
    rowGuardSafe (block.start+offset) values = true ∧ flowShape (block.start+offset) = true ∧
      linkParity (Certificate.source (block.start+offset)) (Certificate.selected (block.start+offset)) = true := by
  unfold checkedStep at checked
  split at checked
  · rename_i accepted
    simp only [prerequisites,Bool.and_eq_true] at accepted
    exact ⟨accepted.1.1.2,accepted.1.2,accepted.2⟩
  · contradiction

theorem checked_agree (block : Block) (offsets : List Nat) (before after : Symbolic.Pair)
    (checked : offsets.foldlM (checkedStep block) before = some after) :
    offsets.foldlM (fun values offset => Symbolic.step (block.start+offset) values) before = some after := by
  induction offsets generalizing before with
  | nil => exact checked
  | cons offset rest ih =>
    cases step : checkedStep block before offset with
    | none => simp only [List.foldlM_cons,step,Bind.bind,Option.bind] at checked; contradiction
    | some next =>
      have tail : rest.foldlM (checkedStep block) next = some after := by
        simpa only [List.foldlM_cons,step,Bind.bind,Option.bind] using checked
      have actual := (checked_one block before next offset step).2.2.2
      simpa only [List.foldlM_cons,actual,Bind.bind,Option.bind] using ih next tail

theorem range_split (size offset : Nat) (bound : offset < size) :
    List.range size = List.range offset ++ offset::(List.range size).drop (offset+1) := by
  have split : List.range size = (List.range size).take offset ++ (List.range size).drop offset :=
    (List.take_append_drop offset (List.range size)).symm
  rw [List.take_range,show min offset size = offset by omega,
    List.drop_eq_getElem_cons (by simpa using bound)] at split
  simpa only [List.getElem_range] using split

theorem checked_at_prefix (block : Block) (offset : Nat) (bound : offset < block.stop-block.start)
    (before final : Symbolic.Pair) (checked : checkedExecute block = some final)
    (ran : ranPrefix block offset = some before) :
    ∃ after, checkedStep block before offset = some after ∧ ranPrefix block (offset+1) = some after := by
  unfold checkedExecute at checked
  rw [range_split _ offset bound,List.foldlM_append] at checked
  cases prefixRun : (List.range offset).foldlM (checkedStep block) (initial block) with
  | none => simp only [prefixRun,Bind.bind,Option.bind] at checked; contradiction
  | some reached =>
    have actual := checked_agree block (List.range offset) (initial block) reached prefixRun
    change ranPrefix block offset = some reached at actual
    have same := Option.some.inj (actual.symm.trans ran)
    subst reached
    cases step : checkedStep block before offset with
    | none => simp only [prefixRun,Bind.bind,Option.bind,List.foldlM_cons,step] at checked; contradiction
    | some after =>
      refine ⟨after,rfl,?_⟩
      unfold ranPrefix
      rw [List.range_succ,List.foldlM_append]
      change (ranPrefix block offset >>= _) = some after
      simp only [ran,Bind.bind,Option.bind,List.foldlM_cons,List.foldlM_nil,
        (checked_one block before after offset step).2.2.2,Pure.pure]

#print axioms checked_at_prefix
end STune.Split.Values
