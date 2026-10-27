import S6.TemplateEntryJoint

-- @ref LLP 0002.003.001#8-the-s6-pilot — normal frozen-IR completion implies actual source completion with the complete shared heap.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

/-- The entry contract is the existing helper contract. The source derivation is
constructed by the joint finite replay; it is not assumed. Private cells and
traces are projected away, while every byte and initialized bit is equal. -/
theorem template_end_refines_surface (a : EntryInput) (c : Config)
    (start limit committed scratch slots fuel : Nat)
    (ready : FrameReady LaserFragment.fn_947 c) (source : Source a c) (tokens : Tokens a c)
    (hstart : start < limit) (hlimit : limit ≤ a.n)
    (tailRoom : TemplateTail a committed scratch slots) (room : limit-start ≤ slots)
    (prefixTokens : TokenPrefix a c committed) (inputs : Inputs c (templateParamEnv start limit scratch))
    (callers : c.callers = []) (values : List Value)
    (normal : (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}).outcome = .returned values) :
    ∃ result final afterReadonly,
      BodyPath layouts templateProgram templateEnd.body
        ⟨templateEntry a c.state start limit scratch,[],["b","start","limit","scratch"]⟩
        (.returned (.optionSize result)) ⟨final,[],afterReadonly⟩ ∧ values = optionSizeValues result ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}).config.state.mem = final.heap.mem ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}).config.state.initialized = final.heap.initialized := by
  obtain ⟨result,last,final,checked,sourceRun,⟨model,rel⟩,mem,initialized⟩ := template_full_ir_source_joint a c start limit committed scratch slots
    ready source tokens hstart hlimit tailRoom room prefixTokens inputs
  obtain ⟨madeFuel,madeFinal,madeRun,madeState,_⟩ := checked_return_run lexerS3 a
    LaserFragment.fn_947.body c last (optionSizeValues result) checked callers
    (by rw [rel.1.1,ready.2.1]; cases result <;> exact ⟨rfl,rfl⟩)
  have actual := (completed_unique lexerS3 {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}
    fuel madeFuel (by rw [normal]; intro bad; cases bad) (by rw [madeRun]; intro bad; cases bad)).trans madeRun
  obtain ⟨afterReadonly,_,sourcePath⟩ := sourceRun ["b","start","limit","scratch"] (by simp [TemplateWritable])
  refine ⟨result,final,afterReadonly,sourcePath,?_,?_,?_⟩
  · rw [actual] at normal
    exact (Outcome.returned.inj normal).symm
  · rw [actual]
    exact (congrArg State.mem madeState).trans mem
  · rw [actual]
    exact (congrArg State.initialized madeState).trans initialized

#print axioms template_end_refines_surface
end S6.Pilot
