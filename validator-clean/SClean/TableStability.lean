import SClean.TableFold
import SClean.TableInterpretation
import SClean.StepStability

/-!
[inferred] Every successful finite-table checker prefix preserves freshness
at its exact absolute source index. Reification retains stable meanings even
for absent table keys. This discharges a semantic row rule's freshness input;
it does not itself provide the row's actual machine interpretation.
-- @ref LLP 0002.003#34-producers — derive freshness from actual checker execution rather than untrusted annotations.
-/
namespace SClean.TableStability
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem reify (keys : List Nat) (index : Nat) (values : Symbolic.Pair)
    (stable : StepStability.Pair index values) :
    StepStability.Pair index (Tables.interpret (Tables.reify keys values)) :=
  ⟨TableInterpretation.stable keys index values.source stable.1,
    TableInterpretation.stable keys index values.target stable.2⟩

theorem row (block : BlockData.Block) (instruction : Arm64.Instr) (offset : Nat)
    (before after : Tables.State)
    (stable : StepStability.Pair (block.start+offset) (Tables.interpret before))
    (checked : TableFold.rowStep block before (instruction,offset) = some after) :
    StepStability.Pair (block.start+(offset+1)) (Tables.interpret after) := by
  unfold TableFold.rowStep at checked
  cases ran : Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction
      (block.target[offset]?.getD none) (Tables.interpret before) with
  | none => simp only [ran,Bind.bind,Option.bind] at checked; contradiction
  | some next =>
    simp only [ran,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
    subst after
    have advanced := StepStability.step (block.start+offset) _ instruction _ _ next stable ran
    simpa only [Nat.add_assoc] using reify (Tables.keys block) (block.start+offset+1) next advanced

theorem fold (block : BlockData.Block) (rows : List TableFold.Row) (offset : Nat)
    (before after : Tables.State) (ordered : TableFold.Ordered offset rows)
    (stable : StepStability.Pair (block.start+offset) (Tables.interpret before))
    (checked : rows.foldlM (TableFold.rowStep block) before = some after) :
    StepStability.Pair (block.start+(offset+rows.length)) (Tables.interpret after) := by
  induction rows generalizing offset before with
  | nil => cases checked; simpa only [List.length_nil,Nat.add_zero] using stable
  | cons item rest ih =>
    obtain ⟨instruction,index⟩ := item
    have same := ordered.1
    change index = offset at same
    subst index
    cases first : TableFold.rowStep block before (instruction,offset) with
    | none => simp only [List.foldlM_cons,first,Bind.bind,Option.bind] at checked; contradiction
    | some middle =>
      have remaining : rest.foldlM (TableFold.rowStep block) middle = some after := by
        simpa only [List.foldlM_cons,first,Bind.bind,Option.bind] using checked
      have next := row block instruction offset before middle stable first
      have result := ih (offset+1) middle ordered.2 next remaining
      simpa only [List.length_cons,Nat.add_assoc,Nat.add_comm 1 rest.length] using result

theorem initial (block : BlockData.Block) :
    StepStability.Pair block.start
      (Tables.interpret (Tables.reify (Tables.keys block) (Symbolic.initial block.live))) :=
  reify (Tables.keys block) block.start (Symbolic.initial block.live) (ValueInterpretation.initial_stable block.start block.live)

theorem execute (block : BlockData.Block) (after : Tables.State)
    (checked : Tables.execute block = some after) :
    StepStability.Pair (block.start+block.source.size) (Tables.interpret after) := by
  have ran : block.source.zipIdx.toList.foldlM (TableFold.rowStep block)
      (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) = some after := by
    rw [Array.foldlM_toList]
    exact checked
  have ordered : TableFold.Ordered 0 block.source.zipIdx.toList := by
    simpa only [Array.toList_zipIdx] using TableFold.ordered_zip block.source.toList 0
  have result := fold block block.source.zipIdx.toList 0 _ after ordered
    (by simpa only [Nat.add_zero] using initial block) ran
  simpa only [Nat.zero_add,Array.length_toList,Array.size_zipIdx] using result

#print axioms row
#print axioms fold
#print axioms execute
end SClean.TableStability
