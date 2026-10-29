import SClean.Split.Values.RowStep
import SClean.PathCompletion

/-!
[inferred] Checked root-return demands include every scalar required by
ValuesRow. The actual final table supplies their equal values, while the
separate saved-link interpretation restores the target's own caller link.
-- @ref LLP 0002.003#34-producers — discharge the terminal value and link obligations.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def EndValues (run : Run) (source target : Arm64.State) : Prop :=
  (∀ r : Fin 31, r.val ∈ [0,1,2] → source.x r = target.x r) ∧
  (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → source.x r = target.x r) ∧
  target.x 30 = run.target.entry.machine.x 30

theorem terminal_demands (row : Demand.Row) (instruction : Instr)
    (checked : Demand.rowCheck row instruction = true)
    (returned : instruction = .branchReg 30 true) (root : (Demand.frame row.context).parent = none) :
    [0,1,2,6,19,20,21,22,23,24,25,26,27,28].all row.out.contains = true := by
  unfold Demand.rowCheck at checked
  simp only [Bool.and_eq_true] at checked
  have terminal := checked.2
  rw [returned] at terminal
  unfold Demand.terminalCheck at terminal
  rw [root] at terminal
  exact terminal

theorem root_is_last (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (root : RootStep (run.target.machine.x 30) cursor.sourceRow cursor.instruction cursor.sourceAfter.machine cursor.targetAfter.machine) :
    cursor.offset+1 = cursor.block.source.size := by
  have within := cursor.bound
  have noInternal : ¬cursor.offset+1 < cursor.block.source.size := by
    intro internal
    have checked := cursor.certificate.flow.internal cursor.offset internal
    simp only [Array.getElem?_eq_getElem cursor.bound,Option.getD_some] at checked
    change Flow.internal (cursor.block.start+cursor.offset) cursor.instruction = true at checked
    rw [root.1] at checked
    cases checked
  omega

theorem block_output (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (done : RowDone run source target cursor) (last : cursor.offset+1 = cursor.block.source.size) :
    ∀ q ∈ cursor.block.out, q ≠ 30 → valid q = true →
      view run.a.frames cursor.sourceAfter.machine q = view run.a.frames cursor.targetAfter.machine q := by
  have size := cursor.certificate.sizes.1
  have nonempty := cursor.certificate.flow.nonempty
  have index : cursor.block.start+cursor.offset = cursor.block.stop-1 := by omega
  have sourceOut : cursor.sourceRow.out = cursor.block.out := by
    change (Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset)).out = _
    rw [index]
    exact cursor.certificate.boundaries.2
  have targetOut : cursor.targetRow.out = cursor.block.out := by
    have checked := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
    have out := target_out _ _ _ _ checked
    simpa only [last,Nat.lt_irrefl,↓reduceIte] using out
  obtain ⟨environment,_bases,left,right⟩ := done.meaning
  have meaning : TableFold.OutputMeaning cursor.block run.a.frames done.after cursor.sourceAfter cursor.targetAfter :=
    ⟨environment,(fun q member allowed => left q (Or.inl (by rw [sourceOut]; exact member)) allowed),
      (fun q member allowed => right q (Or.inl (by rw [targetOut]; exact member)) allowed)⟩
  have full := done.tableRun
  rw [last] at full
  exact TableFold.output cursor.block run.a.frames done.after cursor.sourceAfter cursor.targetAfter meaning
    (prefix_output cursor.block done.after full cursor.certificate.tables)

theorem terminal_values (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (done : RowDone run source target cursor)
    (root : RootStep (run.target.machine.x 30) cursor.sourceRow cursor.instruction cursor.sourceAfter.machine cursor.targetAfter.machine) :
    EndValues run cursor.sourceAfter.machine cursor.targetAfter.machine := by
  have last := root_is_last run source target cursor root
  have equal := block_output run source target cursor done last
  have size := cursor.certificate.sizes.1
  have nonempty := cursor.certificate.flow.nonempty
  have index : cursor.block.start+cursor.offset = cursor.block.stop-1 := by omega
  have sourceOut : cursor.sourceRow.out = cursor.block.out := by
    change (Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset)).out = _
    rw [index]
    exact cursor.certificate.boundaries.2
  have needs := terminal_demands cursor.sourceRow cursor.instruction
    (cursor.certificate.source cursor.offset cursor.bound).2.2 root.1 root.2.1
  have values (r : Fin 31) (member : r.val ∈ [0,1,2,6,19,20,21,22,23,24,25,26,27,28]) (ordinary : r.val ≠ 30) :
      cursor.sourceAfter.machine.x r = cursor.targetAfter.machine.x r := by
    apply ValueInterpretation.register run.a.frames
    apply equal r.val _ ordinary (by simp [valid,SPromote.WordView.valid,r.isLt])
    rw [←sourceOut]
    exact List.contains_iff_mem.mp (List.all_eq_true.mp needs r.val member)
  refine ⟨?_,?_,?_⟩
  · intro r member
    have cases : r.val = 0 ∨ r.val = 1 ∨ r.val = 2 := by simpa only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] using member
    apply values r
    · simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false]
      omega
    · omega
  · intro r lower upper
    apply values r
    · simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false]
      omega
    · omega
  · exact root.2.2.2.2.trans (congrArg (fun state : Arm64.State => state.x 30) (PathCompletion.snapshot run.a run.target run.entry).2.2).symm

#print axioms terminal_values
end SClean.Split.Values
