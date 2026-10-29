import STune.Split.Safety.Facts
import STune.Split.Safety.Meaning

/-! [inferred] The runtime invariant follows exact prefixes of the independently
checked symbolic run. Freshness is checked on those same terms, then given
its ordinary valuation-extension meaning below.
-- @ref LLP 0002.003#34-producers — bind scalar interpretations to the reached finite replay.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

namespace Replay

theorem termPrior_sound (index : Nat) (term : Term) (checked : termPrior index term = true) :
    SClean.Interpretation.Stable index term := by
  induction term with
  | input symbol =>
    apply SClean.Interpretation.input_stable
    simpa only [termPrior,Bool.or_eq_true,decide_eq_true_eq,SClean.Interpretation.prior,SClean.Interpretation.fixed] using checked
  | literal value => exact SClean.Interpretation.literal_stable index value
  | apply operation a b c d iha ihb ihc ihd =>
    simp only [termPrior,Bool.and_eq_true] at checked
    intro left right equal
    simp only [Term.eval,iha checked.1.1.1 left right equal,ihb checked.1.1.2 left right equal,
      ihc checked.1.2 left right equal,ihd checked.2 left right equal]

theorem prior_sound (index : Nat) (values : Pair) (checked : prior index values = true) (q : Nat) (bound : q < 34) :
    SClean.Interpretation.Stable index (values.source q) ∧ SClean.Interpretation.Stable index (values.target q) := by
  have row := List.all_eq_true.mp checked q (List.mem_range.mpr bound)
  exact ⟨termPrior_sound index _ (Bool.and_eq_true_iff.mp row).1,termPrior_sound index _ (Bool.and_eq_true_iff.mp row).2⟩

def prefixRun (block : SClean.BlockData.Block) (offset : Nat) : Option State :=
  ((List.range (block.stop-block.start)).take offset).foldlM (rowStep block) (reify (initial block))

theorem rowStep_values (block : SClean.BlockData.Block) (offset : Nat) (before after : State)
    (checked : rowStep block before offset = some after) :
    prior (block.start+offset) (interpret before) = true ∧
    ∃ values, step block.context (block.start+offset) (interpret before) = some values ∧ after = reify values := by
  unfold rowStep at checked
  split at checked
  · rename_i accepted
    refine ⟨accepted,?_⟩
    cases found : step block.context (block.start+offset) (interpret before) with
    | none => simp only [found,Bind.bind,Option.bind] at checked; contradiction
    | some values =>
      simp only [found,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      exact ⟨values,rfl,checked.symm⟩
  · contradiction

end Replay

theorem Cursor.count (cursor : Cursor) : cursor.block.source.size = cursor.block.stop-cursor.block.start :=
  (SClean.BlockShapeSound.sizes cursor.block cursor.shape).1

theorem Cursor.replay_next (cursor : Cursor) (before : Replay.State)
    (reached : Replay.prefixRun cursor.block cursor.offset = some before) :
    ∃ after, Replay.rowStep cursor.block before cursor.offset = some after ∧
      Replay.prefixRun cursor.block (cursor.offset+1) = some after := by
  obtain ⟨final,whole,_⟩ := cursor.replay.2.2.2
  let rows := List.range (cursor.block.stop-cursor.block.start)
  have bound : cursor.offset < rows.length := by simp only [rows,List.length_range]; rw [←cursor.count]; exact cursor.within
  have selected : rows[cursor.offset]'bound = cursor.offset := List.getElem_range bound
  have split : rows = rows.take cursor.offset ++ cursor.offset::rows.drop (cursor.offset+1) := by
    have equal := List.take_append_drop cursor.offset rows
    rw [List.drop_eq_getElem_cons bound,selected] at equal
    exact equal.symm
  change rows.foldlM (Replay.rowStep cursor.block) (Replay.reify (Replay.initial cursor.block)) = some final at whole
  rw [split,List.foldlM_append] at whole
  change (Replay.prefixRun cursor.block cursor.offset >>= fun state =>
    (cursor.offset::rows.drop (cursor.offset+1)).foldlM (Replay.rowStep cursor.block) state) = some final at whole
  rw [reached] at whole
  cases first : Replay.rowStep cursor.block before cursor.offset with
  | none => simp only [Option.bind_some,List.foldlM_cons,first,Bind.bind,Option.bind] at whole; contradiction
  | some after =>
    refine ⟨after,rfl,?_⟩
    unfold Replay.prefixRun
    rw [List.take_succ,List.getElem?_eq_getElem bound,selected]
    have previous := reached
    unfold Replay.prefixRun at previous
    simp only [Option.toList_some,List.foldlM_append,previous,List.foldlM_cons,List.foldlM_nil,
      Bind.bind,Option.bind,first,Pure.pure]

theorem Cursor.replay_final (cursor : Cursor) (after : Replay.State)
    (last : cursor.offset+1 = cursor.block.source.size)
    (reached : Replay.prefixRun cursor.block (cursor.offset+1) = some after) :
    Replay.output cursor.block (Replay.interpret after) = true := by
  obtain ⟨final,whole,output⟩ := cursor.replay.2.2.2
  have length : cursor.offset+1 = (List.range (cursor.block.stop-cursor.block.start)).length := by
    rw [List.length_range,←cursor.count,last]
  unfold Replay.prefixRun at reached
  rw [length,List.take_length] at reached
  have same := Option.some.inj (reached.symm.trans whole)
  rw [same]
  exact output

theorem meaning_reify (live : List Nat) (values : Replay.Pair) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (holds : Meaning live values.source environment frame state)
    (bounded : RegisterBounds live) :
    Meaning live (Replay.interpret (Replay.reify values)).source environment frame state := by
  intro q member allowed
  have bound : q < 34 := member.elim (fun present => (bounded q present).1) (fun equal => by omega)
  rw [show (Replay.interpret (Replay.reify values)).source q = values.source q from
    SClean.Tables.get_snapshot (List.range 34) values.source q (List.mem_range.mpr bound)]
  exact holds q member allowed

theorem meaning_reify_target (live : List Nat) (values : Replay.Pair) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (holds : Meaning live values.target environment frame state)
    (bounded : RegisterBounds live) :
    Meaning live (Replay.interpret (Replay.reify values)).target environment frame state := by
  intro q member allowed
  have bound : q < 34 := member.elim (fun present => (bounded q present).1) (fun equal => by omega)
  rw [show (Replay.interpret (Replay.reify values)).target q = values.target q from
    SClean.Tables.get_snapshot (List.range 34) values.target q (List.mem_range.mpr bound)]
  exact holds q member allowed

theorem meaning_extend (live : List Nat) (values : Nat → Term) (environment fresh : Variable → Addr)
    (index : Nat) (frame : Addr) (state : Arm64.State) (holds : Meaning live values environment frame state)
    (bounded : RegisterBounds live) (stable : ∀ q, q < 34 → SClean.Interpretation.Stable index (values q)) :
    Meaning live values (SClean.Interpretation.extend environment index fresh) frame state := by
  intro q member allowed
  rw [SClean.Interpretation.old_eval environment index fresh _
    (stable q (member.elim (fun present => (bounded q present).1) (fun equal => by omega)))]
  exact holds q member allowed

theorem meaning_restrict (before after : List Nat) (values : Nat → Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (holds : Meaning before values environment frame state)
    (subset : ∀ q ∈ after, q ∈ before) : Meaning after values environment frame state :=
  fun q member allowed => holds q (member.elim (fun present => Or.inl (subset q present)) Or.inr) allowed

end STune.Split.Safety
