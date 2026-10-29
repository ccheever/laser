import STune.Split.Values.Cursor
import STune.Split.Values.BoundaryFacts

/-!
[inferred] Actual execution advances within a certified block or restarts at
its checked successor. The root starts with the admitted common entry values.
-- @ref LLP 0002.003#34-producers — compose block meanings on the actual trace.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal common nexts

theorem root_claims (block : Certificate.Block) (certificate : Certified 0 block) : block.claims = [] := by
  have checked := (ValueSound.checked 0 (by decide)).2
  rw [certificate.found] at checked
  simp only [Option.getD_some,Symbolic.check,certificate.root,↓reduceIte,Bool.and_eq_true] at checked
  exact List.isEmpty_iff.mp checked.1.2.1

theorem initial_cursor (run : STune.Run) : Nonempty (Cursor run (Reference.state run.a run.target) run.target) := by
  obtain ⟨block,certificate⟩ := certified 0 (by decide)
  have bounds := certificate.bounds
  refine ⟨⟨0,block,certificate,0,by omega,initial block,rfl,?_,initial_meaning block run (root_claims block certificate)⟩⟩
  simpa only [Nat.add_zero,certificate.root] using initial_machine run

theorem row_next (run : STune.Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (done : RowDone run source target cursor) (graph : GraphStep run cursor.index cursor.sourceAfter cursor.targetAfter) :
    Nonempty (Cursor run cursor.sourceAfter cursor.targetAfter) := by
  obtain ⟨next,member,sourcePC,targetPC⟩ := graph
  have nextBound : next < 6027 := by
    obtain ⟨after,step,_⟩ := cursor.certificate.next_prefix cursor.offset cursor.bound cursor.values cursor.ran
    exact (flow_valid cursor.index (checked_semantics cursor.block cursor.values after cursor.offset step).2.1).bounds next member
  have pair := machine_after run cursor.index next source target cursor.machine cursor.instruction cursor.next cursor.indexBound
    rfl rfl done.fields sourcePC targetPC
  by_cases inside : cursor.offset+1 < cursor.block.stop-cursor.block.start
  · have data := cursor.certificate.internal cursor.offset inside
    have sequential : cursor.sourceAfter.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(cursor.index+1)) := by
      change (Arm64.exec cursor.instruction source.machine).pc = _
      rw [sequential_pc cursor.instruction source.machine data,cursor.machine.sourcePC,advance]
    have same : next = cursor.index+1 := coordinate_injective run.a.imageBase next (cursor.index+1)
      (by omega) (by have := cursor.certificate.bounds; dsimp only [Cursor.index] at *; omega) (sourcePC.symm.trans sequential)
    refine ⟨⟨cursor.number,cursor.block,cursor.certificate,cursor.offset+1,inside,done.values,done.ran,?_,done.meaning⟩⟩
    have equalIndex : cursor.block.start+(cursor.offset+1) = next := by dsimp only [Cursor.index] at same; omega
    rw [equalIndex]
    exact pair
  · have last : cursor.index = cursor.block.stop-1 := by
      have := cursor.bound
      have := cursor.certificate.bounds
      dsimp only [Cursor.index]
      omega
    have full : cursor.offset+1 = cursor.block.stop-cursor.block.start := by have := cursor.bound; omega
    have output := cursor.certificate.output done.values (by rw [←full]; exact done.ran)
    have member' : next ∈ actualNext (cursor.block.stop-1) := by rw [←last]; exact member
    obtain ⟨number,block,certificate,starts,entry⟩ := successor_entry cursor.block done.values output next member'
      run.a.imageBase cursor.sourceAfter.machine cursor.targetAfter.machine done.meaning
    have holds := initial_holds block run.a.imageBase cursor.sourceAfter.machine cursor.targetAfter.machine entry
    have based := entry_based block run.a.imageBase cursor.sourceAfter.machine cursor.targetAfter.machine
    refine ⟨⟨number,block,certificate,0,by have := certificate.bounds; omega,initial block,rfl,?_,?_⟩⟩
    · simpa only [Nat.add_zero,starts] using pair
    · exact ⟨entryEnvironment run.a.imageBase cursor.sourceAfter.machine cursor.targetAfter.machine,based.1,based.2,holds.1,holds.2⟩

#print axioms row_next
end STune.Split.Values
