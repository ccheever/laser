import S4Shape.Local
import Validator.Lower.FragmentV1.Simulation.Assembly
import Validator.Lower.FragmentV1.Refinement

-- @ref LLP 0002.003#115-for-ccheever — separate frozen observations from variant deployment.
namespace S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

def SourceComplete (p : Program) : Prop :=
  ∀ a m, InputContract p a m → ∃ ir fuel result observation,
    entryStart p a m = .ok ir ∧ run p fuel ir = result ∧
    observeResult a result = some observation ∧ AccessSafe p a fuel ir ∧
    ImmutablePreserved p a ir.state.mem result.config.state.mem

/-- F's private frame and pool placement may differ; all arbitrary caller bytes
agree. Successful V execution is used only to identify the observation here;
SourceComplete independently supplies V termination and safety. -/
def FrozenObservation (F V : Program) : Prop :=
  ∀ a m ir fuel result observation, InputContract V a m →
    entryStart V a m = .ok ir → run V fuel ir = result →
    observeResult a result = some observation →
    ∃ af mf cf ff rf,
      FragmentV1Machine.SameCaller F a af m mf ∧ InputContract F af mf ∧
      entryStart F af mf = .ok cf ∧ run F ff cf = rf ∧
      observeResult af rf = some observation ∧ AccessSafe F af ff cf ∧
      ImmutablePreserved F af cf.state.mem rf.config.state.mem

/-- RETIRED session-1 proposal. RefinesVia is not adopted. Retained solely to
keep the historical session-1 split checkable; V2 uses canonical Refines. -/
def RefinesVia (F V : Program) (image : FragmentV1Machine.Artifact) : Prop :=
  ProgramContract F ∧ Refines V image ∧ FrozenObservation F V

/-- This is a proved-entry row, never a new public StateRel assumption. -/
def Ingress (p : Program) (image : Image) : Prop :=
  ∀ a m raw,
    InputContract p a m →
    MachineEntry p image.machine.mem image.machine.initialized image.machine.reg a m
      (FragmentV1Machine.lift p a raw) →
    FragmentV1Machine.ArtifactEntryFor p image.toArtifact a (FragmentV1Machine.lift p a raw) →
    ∀ ir, entryStart p a m = .ok ir →
      ∃ n body, Word.Prefix image a n (FragmentV1Machine.lift p a raw) body ∧
        StateRel p image a ir body

/-- Fully proved word assembly over explicit program-specific rows. -/
theorem lowering_assembly (p : Program) (candidate : AllocationCandidate) (image : Image)
    (pc : ProgramContract p)
    (compiled : compiler.compile_with p candidate = .ok image)
    (certificate : Certificate.LoweringCertificate p candidate image)
    (complete : SourceComplete p) (ingress : Ingress p image)
    (coverage : FragmentV1Machine.Coverage p image.toArtifact) :
    Refines p image.toArtifact := by
  have compatible := (placementSound.1 p candidate image compiled).2.2.2.1
  refine ⟨pc, compatible, coverage, ?_⟩
  intro a m initial hc he ha
  have canonical := ha.canonical
  generalize hraw : initial.machine = raw at canonical
  subst initial
  obtain ⟨ir, fuel, result, observation, start, hr, ho, hs, hi⟩ := complete a m hc
  obtain ⟨n, body, prefix_, related⟩ := ingress a m raw hc he ha ir start
  have completion := (Simulation.compileSimulation compiler).compile_simulates
    checkerSound encodeRoundTrip placementSound p candidate image a ir body fuel result
    observation compiled certificate related hr ho hs
  have completion' := completion.prepend prefix_
  refine ⟨ir, start, refinesAt_of_raw_completion p image a ir raw fuel result observation
    ha hr ho hs hi completion', ?_⟩
  exact fun n final hrun hexit => completed_run_abi p image a raw observation completion' n final hrun hexit

/-- RETIRED: this assembly does not state the accepted public claim. -/
theorem frozen_assembly (F V : Program) (candidate : AllocationCandidate) (image : Image)
    (frozenContract : ProgramContract F) (variantContract : ProgramContract V)
    (compiled : compiler.compile_with V candidate = .ok image)
    (certificate : Certificate.LoweringCertificate V candidate image)
    (complete : SourceComplete V) (ingress : Ingress V image)
    (coverage : FragmentV1Machine.Coverage V image.toArtifact)
    (observations : FrozenObservation F V) : RefinesVia F V image.toArtifact :=
  ⟨frozenContract, lowering_assembly V candidate image variantContract compiled certificate complete ingress coverage,
    observations⟩

/-- The machine observation has a finite, safe frozen witness on identical
caller-visible input; V is not the final observation specification. -/
theorem RefinesVia.frozen_witness (h : RefinesVia F V image) (a : EntryInput) (m : Mem)
    (initial : FragmentV1Machine.State) (hc : InputContract V a m)
    (he : MachineEntry V image.model.mem image.model.initialized image.model.reg a m initial)
    (ha : FragmentV1Machine.ArtifactEntryFor V image a initial) :
    ∃ observation af mf cf ff rf machineFuel machineResult,
      FragmentV1Machine.SameCaller F a af m mf ∧ InputContract F af mf ∧
      entryStart F af mf = .ok cf ∧ run F ff cf = rf ∧
      observeResult af rf = some observation ∧ AccessSafe F af ff cf ∧
      ImmutablePreserved F af cf.state.mem rf.config.state.mem ∧
      image.model.run machineFuel initial = some machineResult ∧
      image.model.observation a machineResult = some observation := by
  obtain ⟨ir, start, pointwise, _⟩ := h.2.1.2.2.2 a m initial hc he ha
  obtain ⟨_, _, irFuel, machineFuel, result, machineResult, observation, hr, ho,
    hm, _, hmo, _⟩ := pointwise
  obtain ⟨af, mf, cf, ff, rf, same, contract, startF, runF, observeF, safeF, immutableF⟩ :=
    h.2.2 a m ir irFuel result observation hc start hr ho
  exact ⟨observation, af, mf, cf, ff, rf, machineFuel, machineResult,
    same, contract, startF, runF, observeF, safeF, immutableF, hm, hmo⟩

#print axioms lowering_assembly
#print axioms frozen_assembly
#print axioms RefinesVia.frozen_witness
end S4Shape
