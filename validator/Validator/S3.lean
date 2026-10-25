import Validator.S3.Compilation
import Validator.S3.Memory
import Validator.S3.Raw
import Validator.Lower.FragmentV1.Simulation.Assembly
import Validator.Lower.FragmentV1.Refinement

/-!
[inferred] The S3 headline closes every static, helper and root premise. Its
remaining admissions are solely the independently owned split proof lemmas;
Validator.S3.Axioms audits their exact reachability.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — whole-lexer refinement from raw contractual entries.
-/
namespace Validator.S3
open Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- Assemble one source completion and its encoded execution from entry alone.
The source memory may differ from the raw memory outside contractual regions. -/
theorem lexer_completion (a : EntryInput) (m : Mem) (raw : Arm64.State)
    (hc : InputContract lexerS3 a m)
    (he : MachineEntry lexerS3 lexerMachine.mem lexerMachine.initialized lexerMachine.reg
      a m (FragmentV1Machine.lift lexerS3 a raw))
    (ha : FragmentV1Machine.ArtifactEntry lexerImage.toArtifact a
      (FragmentV1Machine.lift lexerS3 a raw)) :
    ∃ ir fuel result observation,
      entryStart lexerS3 a m = .ok ir ∧ run lexerS3 fuel ir = result ∧
      observeResult a result = some observation ∧ AccessSafe lexerS3 a fuel ir ∧
      ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem ∧
      MachineCompletion lexerImage a (FragmentV1Machine.lift lexerS3 a raw) observation := by
  obtain ⟨ir, fuel, result, observation, start, hr, ho, hs, hi⟩ := source_completion a m hc
  have canonical := RootSplit.Init.entry_config start
  subst ir
  have rawContract : InputContract lexerS3 a raw.mem := input_contract_of_regions a m raw.mem hc he.1
  have rawEntry : MachineEntry lexerS3 lexerMachine.mem lexerMachine.initialized lexerMachine.reg
      a raw.mem (FragmentV1Machine.lift lexerS3 a raw) :=
    ⟨by intros; rfl, he.2⟩
  have static := Simulation.static_of_compile compiler checkerSound placementSound
    lexerS3 lexerAllocation lexerImage lexer_compiles_with ConcreteCertificate.lexer_certificate
  obtain ⟨n, body, hpfx, related⟩ := Simulation.entry_stateRel lexerS3 lexerAllocation lexerImage
    static a raw (RootSplit.Init.config a raw.mem) rawContract rawEntry ha (entry_start a raw.mem)
  have related' : StateRel lexerS3 lexerImage a (RootSplit.Init.config a m) body :=
    stateRel_with_memory lexerS3 lexerImage a (RootSplit.Init.config a raw.mem) body m related
      (fun r hr _ addr inside => he.1 r hr addr inside)
  have completion := (Simulation.compileSimulation compiler).compile_simulates
    checkerSound encodeRoundTrip placementSound lexerS3 lexerAllocation lexerImage a
    (RootSplit.Init.config a m) body fuel result observation lexer_compiles_with
    ConcreteCertificate.lexer_certificate related' hr ho hs
  exact ⟨_, fuel, result, observation, start, hr, ho, hs, hi, completion.prepend hpfx⟩

/-- Full public package: program contract, compatible image, universal coverage,
refinement and the ABI conjunct, with no theorem parameters. -/
theorem lexer_encoded_refines : Refines lexerS3 lexerImage.toArtifact := by
  refine ⟨lexerS3_programContract, lexer_compatible, lexer_coverage, ?_⟩
  intro a m initial hc he ha
  have canonical := ha.canonical
  generalize hraw : initial.machine = raw at canonical
  subst initial
  obtain ⟨ir, fuel, result, observation, start, hr, ho, hs, hi, completion⟩ :=
    lexer_completion a m raw hc he ha
  refine ⟨ir, start, refinesAt_of_raw_completion lexerS3 lexerImage a ir raw fuel result
    observation ha hr ho hs hi completion, ?_⟩
  exact fun n final hrun hexit => completed_run_abi lexerS3 lexerImage a raw observation
    completion n final hrun hexit

/-- Pointwise public form of the package, retaining precisely the entry premises. -/
theorem lexer_encoded_refines_at (a : EntryInput) (m : Mem) (initial : FragmentV1Machine.State)
    (hc : InputContract lexerS3 a m)
    (he : MachineEntry lexerS3 lexerMachine.mem lexerMachine.initialized lexerMachine.reg a m initial)
    (ha : FragmentV1Machine.ArtifactEntry lexerImage.toArtifact a initial) :
    ∃ ir, entryStart lexerS3 a m = .ok ir ∧ RefinesAt lexerS3 lexerMachine a ir initial := by
  obtain ⟨ir, start, refines, _⟩ := lexer_encoded_refines.2.2.2 a m initial hc he ha
  exact ⟨ir, start, refines⟩

/-- Direct execution under the raw ISA, with the same checked IR observation,
actual-store initialization, all prefix monitors and ABI preservation. -/
theorem lexer_arm64_run (a : EntryInput) (raw : Arm64.State)
    (hc : InputContract lexerS3 a raw.mem)
    (he : MachineEntry lexerS3 lexerMachine.mem lexerMachine.initialized lexerMachine.reg
      a raw.mem (FragmentV1Machine.lift lexerS3 a raw))
    (ha : FragmentV1Machine.ArtifactEntry lexerImage.toArtifact a
      (FragmentV1Machine.lift lexerS3 a raw)) :
    ∃ ir irFuel result fuel final observation,
      entryStart lexerS3 a raw.mem = .ok ir ∧ run lexerS3 irFuel ir = result ∧
      observeResult a result = some observation ∧ Arm64.run fuel raw = some final ∧
      final.pc = raw.x 30 ∧ final.x 30 = raw.x 30 ∧ FragmentV1Machine.ABIFrame raw final ∧
      observeChecked a final.mem (initializedAt (entryInitialized lexerS3 a) raw fuel)
        (final.x 0).toNat (final.x 1).toNat (final.x 2).toNat = some observation ∧
      RawRunSafe lexerImage.toArtifact a fuel raw ∧
      (∀ region ∈ entryRegions lexerS3 a, region.writable = false →
        ∀ addr, region.Contains addr → final.mem addr = raw.mem addr) := by
  obtain ⟨ir, irFuel, result, observation, start, hr, ho, _, _, completion⟩ :=
    lexer_completion a raw.mem raw hc he ha
  obtain ⟨fuel, final, hrun, hnormal, hobs, hdata, hfetch, hexit, hsp, hlr, himm, habi,
    hreserved⟩ := completion
  have rawRun : Arm64.run fuel raw = some final.machine := by
    have hp := congrArg (Option.map FragmentV1Machine.State.machine) hrun
    exact (FragmentV1Machine.run_projection fuel (FragmentV1Machine.lift lexerS3 a raw)).symm.trans hp
  have entry := Word.run_entry hrun
  have pc : final.machine.pc = raw.x 30 :=
    hnormal.trans (congrArg (fun snapshot => snapshot.machine.x 30) entry)
  refine ⟨ir, irFuel, result, fuel, final.machine, observation, start, hr, ho, rawRun,
    pc, hlr, habi, ?_, ⟨raw_data_safe a fuel raw hdata, hfetch, hexit, hsp, hreserved⟩, himm⟩
  have init : final.initialized = initializedAt (entryInitialized lexerS3 a) raw fuel :=
    run_initialized fuel (FragmentV1Machine.lift lexerS3 a raw) final hrun
  change observeChecked a final.machine.mem final.initialized (final.machine.x 0).toNat
    (final.machine.x 1).toNat (final.machine.x 2).toNat = some observation at hobs
  simpa only [init] using hobs

/-- Every completed raw run with the public first-return monitor has the ABI
of the headline witness, including constant reserved registers at all prefixes. -/
theorem lexer_abi (a : EntryInput) (raw : Arm64.State)
    (hc : InputContract lexerS3 a raw.mem)
    (he : MachineEntry lexerS3 lexerMachine.mem lexerMachine.initialized lexerMachine.reg
      a raw.mem (FragmentV1Machine.lift lexerS3 a raw))
    (ha : FragmentV1Machine.ArtifactEntry lexerImage.toArtifact a
      (FragmentV1Machine.lift lexerS3 a raw))
    (fuel : Nat) (final : Arm64.State) (hrun : Arm64.run fuel raw = some final)
    (hexit : ∀ k, k ≤ fuel → ∀ state, Arm64.run k raw = some state →
      (k < fuel → FragmentV1Machine.InsideImage lexerImage.words a.imageBase state.pc) ∧
      (k = fuel → state.pc = raw.x 30 ∧ state.pc.toNat % 4 = 0 ∧
        ¬ FragmentV1Machine.InsideImage lexerImage.words a.imageBase state.pc)) :
    FragmentV1Machine.ABIFrame raw final ∧
    (∀ k, k ≤ fuel → ∀ state, Arm64.run k raw = some state →
      state.x 18 = raw.x 18 ∧ state.x 29 = raw.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → state.v r = raw.v r) := by
  obtain ⟨_, _, _, observation, _, _, _, _, _, completion⟩ :=
    lexer_completion a raw.mem raw hc he ha
  have projected : (FragmentV1Machine.run fuel (FragmentV1Machine.lift lexerS3 a raw)).map
      FragmentV1Machine.State.machine = Arm64.run fuel raw :=
    FragmentV1Machine.run_projection fuel (FragmentV1Machine.lift lexerS3 a raw)
  rw [hrun] at projected
  cases liftedRun : FragmentV1Machine.run fuel (FragmentV1Machine.lift lexerS3 a raw) with
  | none => simp [liftedRun] at projected
  | some lifted =>
    have same : lifted.machine = final := Option.some.inj (by simpa [liftedRun] using projected)
    have result := completed_run_abi lexerS3 lexerImage a raw observation completion fuel lifted
      liftedRun hexit
    refine ⟨?_, result.2⟩
    simpa only [same] using result.1

end Validator.S3
