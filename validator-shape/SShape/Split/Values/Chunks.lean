import SShape.Split.Values.MacroStep
import SShape.Split.Values.Scan.Step
import SShape.Split.Values.RegularStep

-- @ref LLP 0002.003#34-producers — expose nonempty live-state chunks for the arbitrary actual source trace.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

structure Chunk (run : SShape.Run) (next : Nat) (left right : List Instr) (source target : FragmentV1Machine.State) : Prop where
  nonempty : left ≠ []
  located : Word.Located STune.tunedImage left source
  projection : project left source = right
  bound : next < 4419
  boundary : boundary next = true
  pair : MachinePair run next (Word.execute left source) (Word.execute right target)
  live : LiveEq (ordinaryLive next) (Word.execute left source).machine (Word.execute right target).machine

 theorem special_chunk (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (atBoundary : boundary index = true) (changed : special index = true)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (code : List Instr) (located : Word.Located STune.tunedImage code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source) :
    ∃ next left right, Chunk run next left right source target := by
  have pureMacro (number : Nat) (nb : number < 4) (same : index = macroStart number) :
      ∃ next left right, Chunk run next left right source target := by
    subst index
    have actual := macro_step run number nb source target pair equal
    have facts := macro_facts number (choose (source.machine.x (macroSrc number))) nb (choose_bound _)
    refine ⟨macroStop number,instructions (plan number (choose (source.machine.x (macroSrc number)))),targetCode number,
      ?_,actual.located,actual.projection,facts.stopBound,facts.boundary,actual.pair,actual.live⟩
    intro empty
    have same := List.map_eq_nil_iff.mp empty
    have nonempty := facts.nonempty
    rw [same] at nonempty
    contradiction
  have sites := special_boundary index bound atBoundary changed
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at sites
  rcases sites with root | first | second | third | fourth
  · subst index
    obtain ⟨mode,mb,actual⟩ := Scan.step run source target pair equal code located returned monitor
    have facts := Scan.facts mode mb
    refine ⟨Scan.stopIndex mode,instructions (Scan.sourcePlan mode),instructions (Scan.targetPlan mode),
      ?_,actual.located,actual.projection,facts.bound,facts.boundary,actual.pair,actual.live⟩
    intro empty
    have same := List.map_eq_nil_iff.mp empty
    have nonempty := facts.nonempty
    rw [same] at nonempty
    contradiction
  · exact pureMacro 0 (by decide) first
  · exact pureMacro 1 (by decide) second
  · exact pureMacro 2 (by decide) third
  · exact pureMacro 3 (by decide) fourth

end SShape.Split.Values
