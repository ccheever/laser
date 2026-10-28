/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/PublicLowering.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ConstantNames
import SPromote.PublicConditional
import SClean.Split.Values.Source.PublicSegments
import SPromote.NoImageBuffer

/-!
[inferred] A finite lowering assembly which retains the public footprint.
Its three strengthened lowering rows remain explicit proof obligations;
ordinary Segment and DataSafe results do not supply those stronger rows.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose and compose the exact remaining source-lowering work.
-/
namespace SClean.Split.Values.Source.PublicLowering
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

structure Caller where
  input : EntryInput
  memory : Mem
  initial : FragmentV1Machine.State
  contract : InputContract lexerS3 input memory
  machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg input memory initial
  artifact : ArtifactEntryFor lexerS3 promotedImage.toArtifact input initial

def Caller.source (caller : Caller) : FragmentV1Machine.State := ShiftedEntry.state caller.input caller.initial
def Caller.sourceInput (caller : Caller) : EntryInput := ShiftedInput.source caller.input

def Related (caller : Caller) (ir : Config) (source : FragmentV1Machine.State) : Prop :=
  S4Homes.StateRel SInline.inlineProgram SInline.inlineRecipeImage caller.sourceInput ir source

def Segment (caller : Caller) (source target : FragmentV1Machine.State) : Prop :=
  PublicSegments.Segment SInline.inlineRecipeImage caller.input.frames caller.input.imageBase source target

structure Rows : Prop where
  ingress : ∀ caller ir,
    entryStart SInline.inlineProgram caller.sourceInput caller.source.machine.mem = .ok ir →
    ∃ body, Segment caller caller.source body ∧ Related caller ir body
  next : ∀ caller ir next source,
    BufferProvenance.ConfigRegions (· ≠ "$image") ir → ConfigNames ir → Related caller ir source →
    Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
    SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
    ∃ target, Segment caller source target ∧ Related caller next target
  terminal : ∀ caller ir source outcome final observation,
    BufferProvenance.ConfigRegions (· ≠ "$image") ir → Related caller ir source →
    Showcase.FragmentV1.step SInline.inlineProgram ir = .halt outcome final →
    observeResult caller.sourceInput ⟨outcome,final⟩ = some observation →
    SafeTransition SInline.inlineProgram caller.sourceInput ir.state final.state →
    ∃ target, Segment caller source target ∧ target.machine.pc = source.entry.machine.x 30

theorem finish (rows : Rows) (caller : Caller) (fuel : Nat) (ir : Config) (source : FragmentV1Machine.State)
    (regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir) (names : ConfigNames ir) (related : Related caller ir source)
    (observation : Showcase.FragmentV1.Observation)
    (observed : observeResult caller.sourceInput (Showcase.FragmentV1.run SInline.inlineProgram fuel ir) = some observation)
    (safe : AccessSafe SInline.inlineProgram caller.sourceInput fuel ir) :
    ∃ target, Segment caller source target ∧ target.machine.pc = source.entry.machine.x 30 := by
  induction fuel generalizing ir source with
  | zero => simp only [Showcase.FragmentV1.run,observeResult] at observed; contradiction
  | succ fuel ih =>
    cases stepped : Showcase.FragmentV1.step SInline.inlineProgram ir with
    | next next =>
      simp only [AccessSafe,stepped] at safe
      obtain ⟨middle,prefixSegment,nextRelated⟩ := rows.next caller ir next source regions names related stepped safe.1
      obtain ⟨target,suffixSegment,returned⟩ := ih next middle
        (BufferProvenance.step _ SInline.inlineProgram ir next regions stepped)
        (names_step caller.sourceInput ir next source related names stepped) nextRelated
        (by simpa only [Showcase.FragmentV1.run,stepped] using observed) safe.2
      have entry := (PublicSegments.erase prefixSegment).entry
      exact ⟨target,PublicSegments.trans prefixSegment suffixSegment,by rw [entry] at returned; exact returned⟩
    | halt outcome final =>
      exact rows.terminal caller ir source outcome final observation regions related stepped
        (by simpa only [Showcase.FragmentV1.run,stepped] using observed)
        (by simpa only [AccessSafe,stepped] using safe)

theorem complete_path (rows : Rows) (caller : Caller) :
    ∃ final, Segment caller caller.source final ∧ final.machine.pc = caller.source.entry.machine.x 30 := by
  have sourceContract := ShiftedContract.input caller.input caller.memory caller.initial caller.contract caller.machine caller.artifact
  have contract : InputContract SInline.inlineProgram caller.sourceInput caller.source.machine.mem := by
    rw [SInline.input_contract_eq]
    exact sourceContract
  obtain ⟨ir,fuel,result,observation,started,executed,observed,safe,_immutable⟩ :=
    (SInline.source_transport_of_indentation ShiftedReplay.indentation).1 caller.sourceInput caller.source.machine.mem contract
  obtain ⟨body,prefixSegment,related⟩ := rows.ingress caller ir started
  obtain ⟨final,suffixSegment,returned⟩ := finish rows caller fuel ir body
    (NoImageBuffer.initial_inline caller.sourceInput caller.source.machine.mem ir started)
    (names_initial caller.sourceInput caller.source.machine.mem ir started) related observation
    (by rw [executed]; exact observed) safe
  have entry := (PublicSegments.erase prefixSegment).entry
  exact ⟨final,PublicSegments.trans prefixSegment suffixSegment,by rw [entry] at returned; exact returned⟩

theorem frozen_placement : ImagePlacement lexerS3 SInline.inlineRecipeImage := by
  simpa only [ImagePlacement,SInline.compatible_eq,SInline.entry_eq] using SourcePlacement.placement

end SClean.Split.Values.Source.PublicLowering
