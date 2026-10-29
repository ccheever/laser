import SShape.Split.Values.Scan.ReadPair
import SShape.Split.Values.Scan.Summaries
import SClean.ReservedPath

-- @ref LLP 0002.003#34-producers — shorten the guarded loop while preserving its actual live state and saved return origins.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal Arm64.exec

structure Result (run : SShape.Run) (mode : Nat) (source target : FragmentV1Machine.State) : Prop where
  located : Word.Located STune.tunedImage (instructions (sourcePlan mode)) source
  projection : project (instructions (sourcePlan mode)) source = instructions (targetPlan mode)
  pair : MachinePair run (stopIndex mode) (Word.execute (instructions (sourcePlan mode)) source)
    (Word.execute (instructions (targetPlan mode)) target)
  live : LiveEq (ordinaryLive (stopIndex mode)) (Word.execute (instructions (sourcePlan mode)) source).machine
    (Word.execute (instructions (targetPlan mode)) target).machine

 theorem step (run : SShape.Run) (source target : FragmentV1Machine.State)
    (pair : MachinePair run 76 source target) (equal : LiveEq (ordinaryLive 76) source.machine target.machine)
    (code : List Instr) (located : Word.Located STune.tunedImage code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source) :
    ∃ mode, mode < 3 ∧ Result run mode source target := by
  obtain ⟨mode,bound,sourceSummary,targetSummary,cursor⟩ := summaries run source target pair equal
    (byte_equal run source target pair equal code located returned monitor)
  have facts := facts mode bound
  have entry : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
  have actual := plan_located (sourcePlan mode) run.a.imageBase (stopIndex mode) source entry facts.valid sourceSummary
  have targetPC : (Word.execute (instructions (targetPlan mode)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point (stopIndex mode)) := by
    have pcs_end (p : Plan) (state : Arm64.State) (stop : Nat) (pcs : PCs run.a.imageBase stop p state) :
        (Lower.execList (instructions p) state).pc = run.a.imageBase+BitVec.ofNat 64 (4*stop) := by
      induction p generalizing state with
      | nil => exact pcs
      | cons item rest ih => exact ih (Arm64.exec item.2 state) pcs.2
    rw [Word.execute_machine]
    exact pcs_end _ _ _ targetSummary
  have projection := (plan_project (sourcePlan mode) run.a.imageBase (stopIndex mode) source entry facts.valid sourceSummary).trans facts.projection
  have values : LiveEq (ordinaryLive (stopIndex mode))
      (Word.execute (instructions (sourcePlan mode)) source).machine (Word.execute (instructions (targetPlan mode)) target).machine := by
    intro q member
    have live := facts.output q member
    let r : Fin 31 := ⟨q,live.1⟩
    simp only [view,SPromote.WordView.view,live.1,↓reduceDIte]
    change (Word.execute (instructions (sourcePlan mode)) source).machine.x r =
      (Word.execute (instructions (targetPlan mode)) target).machine.x r
    rcases live.2 with hit | kept
    · have same : r = 13 := Fin.ext hit
      rw [same,Word.execute_machine,Word.execute_machine]
      exact cursor
    · rw [SClean.RegisterPath.execute _ r source kept.2.1,SClean.RegisterPath.execute _ r target kept.2.2]
      exact equal.register r kept.1
  have link : Links.Tagged run.a.imageBase (run.target.machine.x 30)
      ((Word.execute (instructions (sourcePlan mode)) source).machine.x 30)
      ((Word.execute (instructions (targetPlan mode)) target).machine.x 30) := by
    rw [SClean.RegisterPath.execute _ 30 source facts.sourceLR,SClean.RegisterPath.execute _ 30 target facts.targetLR]
    exact pair.link
  have fields := frame_fields run 76 source target _ _ pair
    (readOnly_frame _ source facts.sourceRO) (readOnly_frame _ target facts.targetRO) link
  have sourceReserved := SClean.ReservedPath.execute (instructions (sourcePlan mode)) source (by
    intro instruction member
    obtain ⟨item,itemMember,same⟩ := List.mem_map.mp member
    rcases item with ⟨index,code⟩
    obtain ⟨bound,found⟩ := facts.valid index code itemMember
    subst instruction
    rw [←found]
    exact source_reserved index bound)
  have targetReserved := SClean.ReservedPath.execute (instructions (targetPlan mode)) target (by
    intro instruction member
    exact shapeReserved_sound instruction (List.all_eq_true.mp facts.targetReserved instruction member))
  refine ⟨mode,bound,actual.1,projection,?_,values⟩
  exact ⟨(Word.execute_entry _ source).trans pair.sourceEntry,(Word.execute_entry _ target).trans pair.targetEntry,
    actual.2,targetPC,sourceReserved.2.1.trans pair.sourceBase,targetReserved.2.1.trans pair.targetBase,
    sourceReserved.1.trans (pair.stack.trans targetReserved.1.symm),fields.memory,fields.link,fields.words⟩

#print axioms step
end SShape.Split.Values.Scan
