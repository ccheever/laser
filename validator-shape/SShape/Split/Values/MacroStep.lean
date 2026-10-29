import SShape.Split.Values.MacroFacts
import SShape.Split.Values.SourceSummary
import SShape.Split.Values.TargetSummary
import SShape.Split.Values.MacroClass
import SClean.ReservedPath

-- @ref LLP 0002.003#34-producers — lift the literal pure CFG proofs to the actual related machines.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal plans Arm64.exec

structure MacroResult (run : SShape.Run) (number band : Nat) (source target : FragmentV1Machine.State) : Prop where
  located : Word.Located STune.tunedImage (instructions (plan number band)) source
  projection : project (instructions (plan number band)) source = targetCode number
  pair : MachinePair run (macroStop number) (Word.execute (instructions (plan number band)) source)
    (Word.execute (targetCode number) target)
  live : LiveEq (ordinaryLive (macroStop number)) (Word.execute (instructions (plan number band)) source).machine
    (Word.execute (targetCode number) target).machine

 theorem macro_step (run : SShape.Run) (number : Nat) (nb : number < 4)
    (source target : FragmentV1Machine.State) (pair : MachinePair run (macroStart number) source target)
    (equal : LiveEq (ordinaryLive (macroStart number)) source.machine target.machine) :
    MacroResult run number (choose (source.machine.x (macroSrc number))) source target := by
  let band := choose (source.machine.x (macroSrc number))
  have bb := choose_bound (source.machine.x (macroSrc number))
  have facts := macro_facts number band nb bb
  have summary := source_summary number band nb bb source.machine run.a.imageBase pair.sourcePC
    (choose_guard (source.machine.x (macroSrc number)))
  have entry : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
  have actual := plan_located (plan number band) run.a.imageBase (macroStop number) source entry facts.valid summary.1
  have projection := (plan_project (plan number band) run.a.imageBase (macroStop number) source entry facts.valid summary.1).trans facts.projection
  have input := equal.register (macroSrc number) facts.input
  have targetValue := target_summary number nb target.machine
  rw [←input,predicate_class number band bb _ (choose_guard (source.machine.x (macroSrc number)))] at targetValue
  have values : LiveEq (ordinaryLive (macroStop number))
      (Word.execute (instructions (plan number band)) source).machine (Word.execute (targetCode number) target).machine := by
    intro q member
    have live := facts.output q member
    let r : Fin 31 := ⟨q,live.1⟩
    simp only [view,SPromote.WordView.view,live.1,↓reduceDIte]
    change (Word.execute (instructions (plan number band)) source).machine.x r =
      (Word.execute (targetCode number) target).machine.x r
    rcases live.2 with hit | kept
    · have same : r = macroDst number := Fin.ext hit
      rw [same,Word.execute_machine,Word.execute_machine,summary.2,targetValue]
      rfl
    · rw [SClean.RegisterPath.execute _ r source kept.2.1,SClean.RegisterPath.execute _ r target kept.2.2]
      exact equal.register r kept.1
  have link : Links.Tagged run.a.imageBase (run.target.machine.x 30)
      ((Word.execute (instructions (plan number band)) source).machine.x 30)
      ((Word.execute (targetCode number) target).machine.x 30) := by
    rw [SClean.RegisterPath.execute _ 30 source facts.sourceLR,SClean.RegisterPath.execute _ 30 target facts.targetLR]
    exact pair.link
  have fields := frame_fields run (macroStart number) source target _ _ pair
    (pure_frame _ source facts.sourcePure) (pure_frame _ target facts.targetPure) link
  have sourceReserved := SClean.ReservedPath.execute (instructions (plan number band)) source (by
    intro instruction member
    obtain ⟨item,itemMember,same⟩ := List.mem_map.mp member
    rcases item with ⟨index,code⟩
    obtain ⟨bound,found⟩ := facts.valid index code itemMember
    subst instruction
    rw [←found]
    exact source_reserved index bound)
  have targetReserved := SClean.ReservedPath.execute (targetCode number) target (by
    intro instruction member
    exact shapeReserved_sound instruction (List.all_eq_true.mp facts.targetReserved instruction member))
  refine ⟨actual.1,projection,?_,values⟩
  refine ⟨?_,?_,actual.2,?_,sourceReserved.2.1.trans pair.sourceBase,
    targetReserved.2.1.trans pair.targetBase,sourceReserved.1.trans (pair.stack.trans targetReserved.1.symm),
    fields.memory,fields.link,fields.words⟩
  · exact (Word.execute_entry _ source).trans pair.sourceEntry
  · exact (Word.execute_entry _ target).trans pair.targetEntry
  · rw [Word.execute_machine,sequential_list_pc _ target.machine facts.targetInternal,pair.targetPC]
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    congr 2
    have length := facts.length
    omega

#print axioms macro_step
end SShape.Split.Values
