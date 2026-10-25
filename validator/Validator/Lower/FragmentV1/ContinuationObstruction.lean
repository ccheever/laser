import Validator.Lower.FragmentV1.Continuations

/-!
[observed] A skip control point admits arbitrary IR tails under StateRel. Two
such tails safely return different consumed counts. This is an interface
counterexample, not a failing guard or an input counterexample in frozen IR.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove the exact obstruction before claiming an instance.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace ContinuationObstruction

def counts (n : Nat) : List Expr :=
  [.lit (.bits .w64 0), .lit (.bits .w64 0), .lit (.bits .w64 (BitVec.ofNat 64 n))]

def injected (ir : Config) (n : Nat) : Config :=
  {ir with todo := [.stmt .skip, .stmt (.ret (counts n))]}

def result (ir : Config) (n : Nat) : Result :=
  ⟨.returned [.bits .w64 0, .bits .w64 0, .bits .w64 (BitVec.ofNat 64 n)],
    {ir with todo := []}⟩

def observation (n : Nat) : Observation := ⟨0,0,n,.tokens []⟩

def ResultShape (ir : Config) : Prop :=
  ir.frame.results = [.int .w64 .unsigned .size,
    .int .w64 .unsigned .size, .int .w64 .unsigned .size] ∧ ir.callers = []

theorem runs (p : Program) (ir : Config) (n : Nat) (h : ResultShape ir) :
    run p 2 (injected ir n) = result ir n := by
  rcases h with ⟨hr, hc⟩
  simp [injected, result, counts, run, step, perform, performStmt, Showcase.FragmentV1.evalList, Showcase.FragmentV1.eval,
    returnValues, hr, hc, Ty.accepts, show (Width.w64 == Width.w64) = true by rfl, pure, bind, Except.bind, Except.pure]

theorem safe (p : Program) (a : EntryInput) (ir : Config) (n : Nat) (h : ResultShape ir) :
    AccessSafe p a 2 (injected ir n) := by
  rcases h with ⟨hr, hc⟩
  simp [AccessSafe, injected, counts, step, perform, performStmt, Showcase.FragmentV1.evalList, Showcase.FragmentV1.eval,
    returnValues, hr, hc, Ty.accepts, show (Width.w64 == Width.w64) = true by rfl, SafeTransition, pure, bind, Except.bind, Except.pure]

theorem observed (a : EntryInput) (ir : Config) (n : Nat)
    (hn : n < 2^64) (ha : n ≤ a.n) :
    observeResult a (result ir n) = some (observation n) := by
  have hv : (BitVec.ofNat 64 n).toNat = n := Nat.mod_eq_of_lt hn
  change observeChecked a ir.state.mem ir.state.initialized 0 0 (BitVec.ofNat 64 n).toNat =
    some (observation n)
  rw [hv]
  simp [observeChecked, observedInitialized, Showcase.FragmentV1.observe, observation, ha]

/-- No static certificate over p/candidate/image can repair an unconstrained
runtime continuation. Nonempty input permits consumed=0 and consumed=1. -/
theorem no_simulation (compiler : Compiler)
    (certificate : Program → AllocationCandidate → Image → Prop)
    (hc : CheckerSound compiler) (he : EncodeRoundTrip compiler) (hp : PlacementSound compiler)
    (p : Program) (candidate : AllocationCandidate) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (rest : List Task)
    (hcompile : compiler.compile_with p candidate = .ok image)
    (hcert : certificate p candidate image)
    (hstate : StateRel p image a {ir with todo := .stmt .skip :: rest} s)
    (hshape : ResultShape ir) (hn : 1 ≤ a.n) : ¬ CompileSimulation compiler certificate := by
  intro sim
  have hzero : StateRel p image a (injected ir 0) s :=
    stateRel_tail p image a ir s (.stmt .skip) rest [.stmt (.ret (counts 0))] hstate
  have hone : StateRel p image a (injected ir 1) s :=
    stateRel_tail p image a ir s (.stmt .skip) rest [.stmt (.ret (counts 1))] hstate
  have h := sim.observations_agree hc he hp p candidate image a
    (injected ir 0) (injected ir 1) s 2 2 (result ir 0) (result ir 1)
    (observation 0) (observation 1) hcompile hcert hzero hone
    (runs p ir 0 hshape) (runs p ir 1 hshape)
    (observed a ir 0 (by decide) (by omega)) (observed a ir 1 (by decide) hn)
    (safe p a ir 0 hshape) (safe p a ir 1 hshape)
  have := congrArg Observation.consumed h
  contradiction

/-- A root body relation at any PC suffices: frozen StateRel permits moving
it to an existing root skip node while keeping the entire data invariant. -/
theorem no_simulation_of_skip_node (compiler : Compiler)
    (certificate : Program → AllocationCandidate → Image → Prop)
    (hc : CheckerSound compiler) (he : EncodeRoundTrip compiler) (hp : PlacementSound compiler)
    (p : Program) (candidate : AllocationCandidate) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State)
    (hcompile : compiler.compile_with p candidate = .ok image)
    (hcert : certificate p candidate image) (hstate : StateRel p image a ir s)
    (hshape : ResultShape ir) (hinput : 1 ≤ a.n)
    (node : NodeBoundary) (hn : node ∈ image.nodes) (hf : node.function = ir.frame.function)
    (hs : node.source = .statement .skip) : ¬ CompileSimulation compiler certificate := by
  have hstate' := stateRel_at_node p image a ir s hstate node hn hf [.stmt .skip]
    (by rw [hs]; rfl)
  exact no_simulation compiler certificate hc he hp p candidate image a ir
    (withPC s (a.imageBase+BitVec.ofNat 64 node.code.startByte)) [] hcompile hcert
    hstate' hshape hinput

#print axioms no_simulation_of_skip_node
#print axioms runs
#print axioms observed
#print axioms no_simulation
end ContinuationObstruction
end Validator.Lower.FragmentV1
