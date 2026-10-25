import Validator.Lower.FragmentV1.Simulation.Expressions
import Validator.Lower.FragmentV1.Simulation.Statements
import Validator.Lower.FragmentV1.Simulation.Frames
import Validator.Lower.FragmentV1.Simulation.Boundary

/-!
[inferred] The only open proofs are the five split lemmas. Assembly is an
ordinary induction over arbitrary finite IR fuel; no source execution or
machine completion is embedded in the static certificate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble every completion conjunct over one actual run.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

/-- All static premises are derived from the checked compiler's guarantees. -/
theorem static_of_compile (compiler : Compiler) (hc : CheckerSound compiler)
    (hp : PlacementSound compiler) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (hcompile : compiler.compile_with p candidate = .ok image)
    (hcert : Certificate.LoweringCertificate p candidate image) : Static p candidate image := by
  obtain ⟨hv, hcheck, ha, hplacement⟩ := hp.1 p candidate image hcompile
  exact ⟨hv, ha, ha.symm ▸ hc p candidate hcheck, hplacement, hcert⟩

/-- A segment's actual stores and placement derive all prefix monitors. -/
theorem segment_prefix (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (hr : StateRel p image a ir s)
    (hs : Word.Segment image s t) : ∃ n, Word.Prefix image a n s t := by
  obtain ⟨instructions, rfl, hl, hsafe⟩ := hs
  have hn : a.imageBase.toNat + 4*image.words.length ≤ 2^64 := by
    rw [← hr.extent]
    exact hr.artifactEntry.noWrap
  exact ⟨instructions.length, Word.prefix_of_path p image a instructions s h.placement
    hr.placed hr.snapshot.1 hr.snapshot.2
    (Word.compatibleRegions_of_stateRel p image a ir s hr)
    hr.artifactEntry.aligned hn hr.extent hl hsafe⟩

/-- Independently kernel-checked assembly: explicit proof interfaces, no holes. -/
theorem finite_run (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (statements : StatementSteps p image)
    (frames : FrameSteps p image) (terminal : TerminalCorrect p image)
    (a : EntryInput) (fuel : Nat) (ir : Config) (s : FragmentV1Machine.State)
    (observation : Observation) (hr : StateRel p image a ir s)
    (ho : observeResult a (run p fuel ir) = some observation)
    (hs : AccessSafe p a fuel ir) : MachineCompletion image a s observation := by
  induction fuel generalizing ir s with
  | zero => simp [run, observeResult] at ho
  | succ fuel ih =>
    cases hstep : step p ir with
    | next next =>
      have safe : SafeTransition p a ir.state next.state ∧ AccessSafe p a fuel next := by
        simpa only [AccessSafe, hstep] using hs
      have advance : ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
        by_cases transfer : FrameTransfer ir
        · exact frames a ir next s hr transfer hstep safe.1
        · exact statements a ir next s hr transfer hstep safe.1
      obtain ⟨t, path, related⟩ := advance
      have tail := ih next t related (by simpa only [run, hstep] using ho) safe.2
      obtain ⟨n, hpfx⟩ := segment_prefix p candidate image h a ir s t hr path
      exact tail.prepend hpfx
    | halt outcome final =>
      exact terminal a ir final s outcome observation hr hstep
        (by simpa only [run, hstep] using ho) (by simpa only [AccessSafe, hstep] using hs)

/-- The concrete instance has exactly the split-lemma dependencies. -/
theorem compileSimulation (compiler : Compiler) :
    CompileSimulation compiler Certificate.LoweringCertificate := by
  constructor
  intro hc _he hp p candidate image a ir initial irFuel result observation hcompile hcert hr hrun ho hs
  have static := static_of_compile compiler hc hp p candidate image hcompile hcert
  have expressions := expression_correct p candidate image static
  exact finite_run p candidate image static
    (statement_steps p candidate image static expressions)
    (frame_steps p candidate image static expressions)
    (terminal_completion p candidate image static expressions)
    a irFuel ir initial observation hr (hrun ▸ ho) hs

/-- Raw-entry clients compose ingress with the same body completion. -/
theorem raw_completion (compiler : Compiler) (hc : CheckerSound compiler)
    (he : EncodeRoundTrip compiler) (hp : PlacementSound compiler)
    (p : Program) (candidate : AllocationCandidate) (image : Image)
    (hcompile : compiler.compile_with p candidate = .ok image)
    (hcert : Certificate.LoweringCertificate p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hcontract : InputContract p a raw.mem)
    (hentry : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (FragmentV1Machine.lift p a raw))
    (hartifact : FragmentV1Machine.ArtifactEntryFor p image.toArtifact a (FragmentV1Machine.lift p a raw))
    (hstart : entryStart p a raw.mem = .ok ir) (fuel : Nat) (result : Result) (observation : Observation)
    (hrun : run p fuel ir = result) (ho : observeResult a result = some observation)
    (hs : AccessSafe p a fuel ir) :
    MachineCompletion image a (FragmentV1Machine.lift p a raw) observation := by
  have static := static_of_compile compiler hc hp p candidate image hcompile hcert
  obtain ⟨n, body, hpfx, related⟩ := entry_stateRel p candidate image static a raw ir
    hcontract hentry hartifact hstart
  exact ((compileSimulation compiler).compile_simulates hc he hp p candidate image a ir body
    fuel result observation hcompile hcert related hrun ho hs).prepend hpfx

#print axioms static_of_compile
#print axioms segment_prefix
#print axioms finite_run
#print axioms compileSimulation
#print axioms raw_completion
end Validator.Lower.FragmentV1.Simulation
