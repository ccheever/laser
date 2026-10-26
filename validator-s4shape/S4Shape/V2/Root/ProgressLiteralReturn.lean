import S4Shape.V2.Root.ProgressLiteralSyntax
import S4Shape.V2.Root.LockstepScalar
import Validator.Showcase.LexerCore.RootObservation.Code

/-!
[observed] The literal return selects the same token count and returns the same
three words as the frozen root. The removed copies do not touch public memory.
-- @ref LLP 0002.003#118-s4-the-route — per-instance replay of the quoted root's terminal region.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def returnEnv (s : LexState) (consumed : Nat) : Symbolic.Env :=
  ("$ifResult335",u64 (RootSplit.Observation.visibleCount s)) :: RootSplit.Observation.env s consumed

private theorem declared : shapeRoot.locals.find? (fun d => decide (d.name = "$ifResult335")) =
    some ⟨"$ifResult335",.int .w64 .unsigned .size,"$ifResult335"⟩ := rfl

theorem return_exec (s : LexState) (consumed : Nat) (nref : s.nref < 2^64) :
    Symbolic.exec shapeRoot.locals RootSplit.Observation.keep Symbolic.noLengths (RootSplit.Observation.env s consumed) returnSetup =
      .ok (returnEnv s consumed,some [u64 (RootSplit.Observation.visibleCount s),u64 s.nref,u64 consumed]) := by
  have bits : (BitVec.ofNat 64 s.nref = 0#64) ↔ s.nref = 0 := by
    constructor
    · intro h
      have hn := congrArg BitVec.toNat h
      simpa [BitVec.toNat_ofNat,Nat.mod_eq_of_lt nref] using hn
    · intro h; simp [h]
  rw [return_setup_shape]
  by_cases zero : s.nref = 0 <;>
    simp [Symbolic.exec,returnSelect,returnCondition,Symbolic.eval,Symbolic.evalList,
      RootSplit.Observation.env,Symbolic.read,List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      declared,RootSplit.Observation.keep,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,Width.bits,Value.asBool,
      unsigned_eq,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt nref,
      zero,bits,returnEnv,returnExprs,RootSplit.Observation.visibleCount,
      evalBinary,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,Signedness.ctorIdx]

/-- The relation at the final scalar region fixes the actual two task lists,
retained reads, and public initialization; no future-run premise occurs. -/
structure ReturnPair (af : EntryInput) (c d : Config) where
  state : LexState
  consumed : Nat
  refusalBound : state.nref < 2^64
  frozenLive : LiveFrame LaserFragment.fn_935 c
  variantLive : LiveFrame shapeRoot d
  frozenTodo : c.todo = [.stmt RootSplit.returnSetup]
  variantTodo : d.todo = [.stmt returnSetup]
  frozenCallers : c.callers = []
  variantCallers : d.callers = []
  frozenReads : Inputs c (RootSplit.Observation.env state consumed)
  variantReads : Inputs d (RootSplit.Observation.env state consumed)
  initialized : PublicInitialized af c d

/-- Complete both real scalar regions and identify the frozen result at any
returning fuel. This closes terminal replay, including variant protection. -/
theorem return_replay (af av : EntryInput) (c d : Config) (paired : ReturnPair af c d)
    (fuel : Nat) (frozen : Result) (executed : run lexerS3 fuel c = frozen)
    (returned : ∃ values, frozen.outcome = .returned values) :
    Nonempty (ReplayResult af av frozen d) := by
  let values := [u64 (RootSplit.Observation.visibleCount paired.state),u64 paired.state.nref,u64 paired.consumed]
  obtain ⟨source⟩ := Lockstep.scalar_return lexerS3 af c RootSplit.returnSetup
    LaserFragment.fn_935.locals RootSplit.Observation.keep (RootSplit.Observation.env paired.state paired.consumed)
    (RootSplit.Observation.finalEnv paired.state paired.consumed) values paired.frozenTodo paired.frozenCallers
    paired.frozenLive.shape paired.frozenLive.distinct (agrees_of_inputs paired.frozenReads)
    (RootSplit.Observation.setup_exec paired.state paired.consumed paired.refusalBound)
    (by rw [paired.frozenLive.results]; rfl)
    (by rw [paired.frozenLive.results]; rfl)
  obtain ⟨variant⟩ := Lockstep.scalar_return shapeProgram av d returnSetup
    shapeRoot.locals RootSplit.Observation.keep (RootSplit.Observation.env paired.state paired.consumed)
    (returnEnv paired.state paired.consumed) values paired.variantTodo paired.variantCallers
    paired.variantLive.shape paired.variantLive.distinct (agrees_of_inputs paired.variantReads)
    (return_exec paired.state paired.consumed paired.refusalBound)
    (by rw [paired.variantLive.results]; rfl)
    (by rw [paired.variantLive.results]; rfl)
  have same : source.result = frozen := by
    apply completed_results_eq lexerS3 c source.fuel fuel _ _ source.executed executed
    · rw [source.returned]; intro impossible; cases impossible
    · obtain ⟨vs,h⟩ := returned
      rw [h]; intro impossible; cases impossible
  exact ⟨{
    fuel := variant.fuel
    result := variant.result
    values := values
    run := variant.executed
    returned := variant.returned
    outcome := by rw [variant.returned,← same,source.returned]
    initialized := by
      intro addr visible
      rw [← same,source.initialized,variant.initialized]
      exact paired.initialized addr visible
    safe := variant.safe
    immutable := variant.immutable }⟩

#print axioms return_exec
#print axioms return_replay
end S4Shape.V2.RootProgress.Literal
