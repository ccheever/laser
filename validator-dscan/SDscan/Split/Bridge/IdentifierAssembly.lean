import SDscan.Split.Bridge.Slices
import SDscan.Split.Bridge.InlineAssembly
import SDscan.Split.Assembly

/-! [observed] Checked local-to-global identifier assembly. The generic
ReplayPrinciple and each slice are explicit hypotheses; no slice proof is
hidden in a new axiom or a caller-side completion assumption.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive a complete certificate from local steps on one invariant.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem replayPolicy_fields (a : EntryInput) (slots : List Nat)
    (code : List Instr) (state : FragmentV1Machine.State)
    (policy : PolicyPath (ReplayPolicy a slots) code state) :
    Word.Safe code state ∧ (∀ instruction ∈ code, ReservedInstruction instruction) ∧
      PolicyPath (Footprint a slots) code state := by
  induction code generalizing state with
  | nil => exact ⟨trivial,by simp,trivial⟩
  | cons instruction rest ih =>
    obtain ⟨safe,reserved,footprints⟩ := ih (Word.exec instruction state) policy.2
    refine ⟨⟨policy.1.safe,safe⟩,?_,⟨policy.1.footprint,footprints⟩⟩
    intro other member
    rcases List.mem_cons.mp member with equal | later
    · subst other; exact policy.1.reserved
    · exact reserved other later

theorem identifier_local (p : PSlice) (o : OSlice)
    (helper : IHelperSlice) (inlineStep : IInlineSlice)
    (c : IdentifierContext) (slots : List Nat) (good : GoodSlots slots) :
    LocalReplay c.old.shaped (before 2) c.run.target
      (IdentifierRelated c slots) (ReplayPolicy c.old.a slots) := by
  refine ⟨o.initial c slots good,?_⟩
  intro head instruction tail target split related
  have policy := p c.old slots good
  by_cases atHelper : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+7328
  · exact helper c slots good policy head instruction tail target split related atHelper
  · by_cases atInline : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+13440
    · exact inlineStep c slots good policy head instruction tail target split related atInline
    · exact o.ordinary c slots good policy head instruction tail target split related atHelper atInline

theorem identifier_path (replay : ReplayPrinciple) (p : PSlice) (o : OSlice)
    (helper : IHelperSlice) (inlineStep : IInlineSlice) (e : ESlice)
    (c : IdentifierContext) (slots : List Nat) (good : GoodSlots slots) :
    Nonempty (ReplayPath 2 c.old.a c.run.target c.old.observation slots) := by
  obtain ⟨code,path,related⟩ := replay c.old.shaped (before 2) c.run.target
    (IdentifierRelated c slots) (ReplayPolicy c.old.a slots)
    (identifier_local p o helper inlineStep c slots good)
  have fields := replayPolicy_fields c.old.a slots code c.run.target path.holds
  have endpoint := e c slots good _ related
  exact ⟨⟨code,path.decoded,fields.1,path.inCode,fields.2.1,fields.2.2,
    endpoint.returned,endpoint.observed,endpoint.abi⟩⟩

/-- [observed] This preparation uses only the closed Helper and shape rows. -/
theorem identifier_context (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (before 2).machine.mem (before 2).machine.initialized
      (before 2).machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 (before 2).toArtifact a initial) :
    ∃ c : IdentifierContext, c.run.a = a ∧ c.run.target = initial := by
  have first := refines_of_transfer 0 SShape.lexer_shaped_refines HelperIdent.proof
  obtain ⟨run,input,_memory,target,_rest⟩ :=
    SourceWitness.paired 1 first a memory initial contract machine entry
  obtain ⟨old,oldInput,oldTarget⟩ := InlineIdent.original_run run
  exact ⟨⟨run,old,oldInput,oldTarget⟩,input,target⟩

theorem identifierBridge_of_slices (replay : ReplayPrinciple) (p : PSlice) (o : OSlice)
    (helper : IHelperSlice) (inlineStep : IInlineSlice) (e : ESlice) : IdentifierBridge := by
  intro slots good a memory initial contract machine entry
  obtain ⟨c,input,target⟩ := identifier_context a memory initial contract machine entry
  have path := identifier_path replay p o helper inlineStep e c slots good
  have oldInput : c.old.a = a := c.input.trans input
  have oldTarget : c.old.target = scalarInitial 2 a initial := by
    rw [c.initial]
    change Reference.state 0 c.run.a (Reference.state 1 c.run.a c.run.target) = _
    rw [input,target]
    rfl
  rw [oldInput,target] at path
  exact ⟨c.old,oldInput,oldTarget,path⟩

#print axioms identifier_context
#print axioms identifierBridge_of_slices
end SDscan.Split.Bridge
