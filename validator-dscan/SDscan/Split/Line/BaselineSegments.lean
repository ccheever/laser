import SDscan.Split.Line.BaselineNewline

/-! [observed] The segment construction follows the independently checked
SShape memory traversal. [inferred] Each emitted segment additionally carries
its actual target memory footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — extend real predecessor chunks with target provenance without assuming a new dscan row.
-/
namespace SDscan.Split.Line.Baseline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SShape.Split.Memory
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure ScopedSegment (run : SShape.Run) (head remaining : List Instr) (target : FragmentV1Machine.State) where
  segment : SShape.Split.Memory.Segment run head remaining target
  domain : Path run.a segment.emitted target
  stores : Stores run.a segment.emitted target

theorem segment_domain (run : SShape.Run) (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (special : Demand.special i = true)
    (pair : Machine run i (Trace.stateAt run head) target) : Nonempty (ScopedSegment run head remaining target) := by
  have entry : (Trace.stateAt run head).entry.input.imageBase = run.a.imageBase := congrArg EntryInput.imageBase (Trace.entry run head)
  by_cases newline : i = 76
  · subst i
    let k := Newline.choice (Trace.stateAt run head).machine
    have covered := Newline.covered (Trace.stateAt run head).machine
    have kBound : k < 3 := covered.1
    have condition : Newline.Condition k (Trace.stateAt run head).machine := covered.2
    have control := Newline.source_control k kBound (Trace.stateAt run head) run.a.imageBase pair.sourcePC condition
    have located := Newline.located_path k kBound run.a.imageBase (Trace.stateAt run head) entry control.1
    obtain ⟨suffix,shape⟩ := consume run head remaining (Newline.old k) split located
    have all : run.instructions = head++Newline.old k++suffix := by
      rw [shape] at split
      simpa only [List.append_assoc] using split
    have result := Newline.step run head suffix target pair k kBound condition all
    have fields := Newline.exit_fields k kBound
    have positive : Newline.old k ≠ [] := by
      intro empty
      exact (Newline.path_bounds k kBound).1 (List.map_eq_nil_iff.mp empty)
    exact ⟨⟨⟨Newline.old k,positive,suffix,shape,Newline.new k,
      Newline.projected k kBound run.a.imageBase (Trace.stateAt run head) entry control.1,
      Newline.exit k,fields.1,Demand.next_boundary 76 bound outside (Newline.exit k) fields.2.1,result⟩,newline_domain run head suffix target pair k kBound all,newline_stores run.a k kBound target⟩⟩
  · obtain ⟨m,start,verified⟩ := macro_at i special newline
    have pairM : Machine run m.start (Trace.stateAt run head) target := by rw [start]; exact pair
    obtain ⟨words,positive,located,projected,result⟩ := MacroData.step run m verified (Trace.stateAt run head) target entry pairM
    obtain ⟨suffix,shape⟩ := consume run head remaining words split located
    have fields := MacroData.interface m verified.checked
    have mBound : m.start < 4419 := by rw [start]; exact bound
    have mOutside : Demand.interior m.start = false := by rw [start]; exact outside
    have pure := verified.checked
    simp only [MacroData.regionCheck,Bool.and_eq_true,decide_eq_true_eq] at pure
    exact ⟨⟨⟨words,positive,suffix,shape,m.target,projected,m.stop,fields.bound,
      Demand.next_boundary m.start mBound mOutside m.stop fields.successor,result⟩,pure_path run.a m.target target pure.1.2,pure_stores run.a m.target target pure.1.2⟩⟩

#print axioms segment_domain
end SDscan.Split.Line.Baseline
