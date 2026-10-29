/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/TerminalStart.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.TerminalFacts
import S4Homes.Recipe.R4Rows

/-!
[inferred] An observable root return starts at the checked suffix and carries
the actual saved host address. No initialized private padding is assumed.
-- @ref LLP 0002.003#118-s4-the-route — derive terminal PC and saved LR from the full source home relation.
-/
namespace SClean.Split.Values.Source.TerminalStart
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem facts (caller : PublicLowering.Caller) (ir final : Config) (source : FragmentV1Machine.State)
    (outcome : Outcome) (observation : Showcase.FragmentV1.Observation)
    (related : PublicLowering.Related caller ir source)
    (halted : Showcase.FragmentV1.step SInline.inlineProgram ir = .halt outcome final)
    (observed : observeResult caller.sourceInput ⟨outcome,final⟩ = some observation) :
    source.machine.pc = (caller.input.imageBase+72)+BitVec.ofNat 64 (4*1578) ∧
      Links.Holds (Links.sourceValue (caller.input.imageBase+72) (source.entry.machine.x 30))
        caller.input.frames (Links.atRow 0 1578) source.machine := by
  obtain ⟨expressions,rest,ntok,nref,consumed,todo,callers,_shape,values,_checked⟩ :=
    Simulation.Boundary.observable_step SInline.inlineProgram caller.sourceInput ir final outcome observation halted observed
  obtain ⟨e0,e1,e2,returnExpressions,_eval0,_eval1,_eval2⟩ :=
    Simulation.Boundary.evalList_three ir.frame ir.state expressions _ _ _ values
  have root := S4Homes.R4.terminal_root SInline.inlineProgram SInline.inlineRecipeImage caller.sourceInput ir source related callers
  obtain ⟨node,member,function,code,pc⟩ := S4Homes.R4.terminal_node SInline.inlineProgram SInline.inlineRecipeImage
    caller.sourceInput ir source related expressions rest todo
  have nodeFunction : node.function = "lex_spans" := function.trans root
  have count : expressions.length = 3 := by rw [returnExpressions]; rfl
  have checked := List.all_eq_true.mp TerminalFacts.nodes_checked node member
  rw [nodeFunction,code] at checked
  simp only [count,beq_self_eq_true,ite_true] at checked
  have address : node.code.startByte = 6312 := of_decide_eq_true checked
  refine ⟨?_,?_⟩
  · rw [address] at pc
    exact pc
  · have saved := related.savedLinks
    simp only [callers,List.map_nil,SavedLinkRel] at saved
    obtain ⟨_root,layout,layoutMember,layoutFunction,_initialized,link⟩ := saved
    have function : layout.function = "lex_spans" := layoutFunction.trans root
    have frameChecked := List.all_eq_true.mp TerminalFacts.frames_checked layout layoutMember
    rw [function] at frameChecked
    change decide (layout.offset+layout.savedLink = 20232) = true at frameChecked
    have offset := of_decide_eq_true frameChecked
    change source.machine.mem.readLE (caller.input.frames+BitVec.ofNat 64 (layout.offset+layout.savedLink)) 8 = source.entry.machine.x 30 at link
    rw [offset] at link
    intro location tag known
    rw [TerminalFacts.initial_origin] at known
    simp only [Abstract.lookup] at known
    split at known
    · rename_i same
      subst location
      have origin : 0 = tag := Option.some.inj known
      subst tag
      change source.machine.mem.readLE (caller.input.frames+BitVec.ofNat 64 20232) 8 = source.entry.machine.x 30
      exact link
    · contradiction

#print axioms facts
end SClean.Split.Values.Source.TerminalStart
