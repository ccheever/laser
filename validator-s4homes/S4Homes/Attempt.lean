import S4Homes.Compiler
import S4Homes.Relation
import S4Homes.Homes
import S4Homes.R4Boundary
import S4Homes.R3Steps
import S4Homes.R1.Actual
import Validator.S3.Compilation
import Validator.S3.Memory
import Validator.Lower.FragmentV1.Refinement
import Validator.Lower.FragmentV1.Structured

/-!
[inferred] S4 proof attempt, isolated from the S3 closure. The four provisional
rows are enumerated in S4HOMES-SPLIT.md; their composition is kernel checked.
-- @ref LLP 0002.003#115-for-ccheever — split first and retain the proved incumbent.
-/
namespace Validator.Lower.FragmentV1.S4Homes
open Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1Alloc
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- The checked compiler's actual image; the fallback is unreachable once R1 closes. -/
@[irreducible] def lexerImage : Image :=
  match (compiler nozeroWide).compile_with lexerS3 lexerAllocation with
  | .ok image => image
  | .error _ => FragmentV1Alloc.lexerImage

-- R1: exact compiler instance, not an asserted externally generated word list.
theorem lexer_compiles :
    (compiler nozeroWide).compile_with lexerS3 lexerAllocation = .ok lexerImage := by
  exact configured_compiles% lexerImage

def NextCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → step p ir = .next next →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def TerminalCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir final s outcome observation, StateRel p image a ir s →
    step p ir = .halt outcome final → observeResult a ⟨outcome, final⟩ = some observation →
    SafeTransition p a ir.state final.state → MachineCompletion image a s observation

def IngressCorrect (p : Program) (image : Image) : Prop :=
  ∀ (a : EntryInput) (raw : Arm64.State) (ir : Config),
    InputContract p a raw.mem →
    MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (FragmentV1Machine.lift p a raw) →
    FragmentV1Machine.ArtifactEntryFor p image.toArtifact a (FragmentV1Machine.lift p a raw) →
    entryStart p a raw.mem = .ok ir →
    ∃ fuel body, Word.Prefix image a fuel (FragmentV1Machine.lift p a raw) body ∧
      StateRel p image a ir body

-- R3: expression, statement and call/return transitions over arbitrary programs.
theorem step_simulates (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) : NextCorrect p image := by
  exact R3.step_simulates p candidate image compiled homes

-- R4: raw ingress without eager initialization and the actual terminal run.
theorem boundary_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) : IngressCorrect p image ∧ TerminalCorrect p image := by
  exact R4.boundary_correct p candidate image compiled homes

/-- R5 assembly: located paths supply all prefix monitors without HomeStorage. -/
theorem segment_prefix (p : Program) (image : Image) (placement : ImagePlacement p image)
    (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (hr : StateRel p image a ir s) (hs : Word.Segment image s t) :
    ∃ n, Word.Prefix image a n s t := by
  obtain ⟨instructions, rfl, located, safe⟩ := hs
  have nowrap : a.imageBase.toNat + 4*image.words.length ≤ 2^64 := by
    rw [← hr.extent]
    exact hr.artifactEntry.noWrap
  have compatible : Word.CompatibleRegions s := by
    rw [Word.CompatibleRegions, hr.snapshot.2]
    exact hr.entryContract.2.2.2.2.2.2.2.1
  exact ⟨instructions.length, Word.prefix_of_path p image a instructions s placement
    hr.placed hr.snapshot.1 hr.snapshot.2 compatible hr.artifactEntry.aligned nowrap
    hr.extent located safe⟩

/-- Ordinary finite-fuel induction; no source or machine completion in static premises. -/
theorem finite_run (p : Program) (image : Image) (placement : ImagePlacement p image)
    (steps : NextCorrect p image) (terminal : TerminalCorrect p image)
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
      obtain ⟨t, path, related⟩ := steps a ir next s hr hstep safe.1
      have tail := ih next t related (by simpa only [run, hstep] using ho) safe.2
      obtain ⟨n, hpfx⟩ := segment_prefix p image placement a ir s t hr path
      exact tail.prepend hpfx
    | halt outcome final =>
      exact terminal a ir final s outcome observation hr hstep
        (by simpa only [run, hstep] using ho) (by simpa only [AccessSafe, hstep] using hs)

theorem lexer_encoded_refines : Refines lexerS3 lexerImage.toArtifact := by
  have placement := ((placementSound nozeroWide).1 _ _ _ lexer_compiles).2.2.2
  have compatible := placement.1
  refine ⟨lexerS3_programContract, compatible, FragmentV1Machine.universal_coverage _ compatible, ?_⟩
  intro a m initial hc he ha
  have canonical := ha.canonical
  generalize hraw : initial.machine = raw at canonical
  subst initial
  have rawContract := Validator.S3.input_contract_of_regions a m raw.mem hc he.1
  have rawEntry : MachineEntry lexerS3 lexerImage.machine.mem lexerImage.machine.initialized
      lexerImage.machine.reg a raw.mem (FragmentV1Machine.lift lexerS3 a raw) :=
    ⟨by intros; rfl, he.2⟩
  obtain ⟨ir, fuel, result, observation, start, run, observed, safe, immutable⟩ :=
    Validator.S3.source_completion a m hc
  have canonicalIR := RootSplit.Init.entry_config start
  subst ir
  obtain ⟨_, body, hpfx, related⟩ :=
    (boundary_correct _ _ _ lexer_compiles home_laws).1 a raw _ rawContract rawEntry ha
      (Validator.S3.entry_start a raw.mem)
  have related' := with_memory lexerS3 lexerImage a _ body m related
    (fun r hr _ addr inside => he.1 r hr addr inside)
  have completion := (finite_run lexerS3 lexerImage placement
    (step_simulates _ _ _ lexer_compiles home_laws)
    (boundary_correct _ _ _ lexer_compiles home_laws).2 a fuel _ body observation
    related' (run ▸ observed) safe).prepend hpfx
  refine ⟨_, start, refinesAt_of_raw_completion lexerS3 lexerImage a _ raw fuel result
    observation ha run observed safe immutable completion, ?_⟩
  exact fun n final hrun hexit => completed_run_abi lexerS3 lexerImage a raw observation
    completion n final hrun hexit

#print axioms segment_prefix
#print axioms finite_run
#print axioms lexer_encoded_refines
end Validator.Lower.FragmentV1.S4Homes
