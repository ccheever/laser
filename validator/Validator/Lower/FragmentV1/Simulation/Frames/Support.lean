import Validator.Lower.FragmentV1.Simulation.Frames.Build
import Validator.Lower.FragmentV1.Simulation.Frames.Buffers

/-!
[inferred] Builder success is a syntactic fact about emitted code. These
inversions recover successful sub-builders and the private-actual exclusion;
they assert nothing about source or encoded execution.
-- @ref LLP 0002.003#34-producers — derive support restrictions from actual successful recipes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def BuildRuns (action : Build α) : Prop := ∃ input value output, action.run input = .ok (value, output)

theorem buildRuns_bind {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : BuildRuns action ∧ ∃ value, BuildRuns (next value) := by
  obtain ⟨input, result, output, h⟩ := h
  rw [StateT.run_bind] at h
  cases first : action.run input with
  | error message => simp [first, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨value, state⟩
    have last : (next value).run state = .ok (result, output) := by
      simpa [first, bind, Except.bind] using h
    exact ⟨⟨input, value, state, first⟩, value, state, result, output, last⟩

theorem buildRuns_head {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : BuildRuns action := (buildRuns_bind h).1

theorem buildRuns_tail {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : ∃ value, BuildRuns (next value) := (buildRuns_bind h).2

theorem buildRuns_lift {action : LowerM α} {next : α → Build β}
    (h : BuildRuns (monadLift action >>= next)) : ∃ value, action = .ok value ∧ BuildRuns (next value) := by
  cases action with
  | error message => obtain ⟨_, _, _, h⟩ := h; cases h
  | ok value => exact ⟨value, rfl, h⟩

theorem not_buildRuns_error (error : CompileError) : ¬ BuildRuns (throw error : Build α) := by
  rintro ⟨_, _, _, h⟩
  cases h

theorem foldlM_member_runs (xs : List α) (f : β → α → Build β) (initial : β)
    (h : BuildRuns (xs.foldlM f initial)) (x : α) (member : x ∈ xs) :
    ∃ acc, BuildRuns (f acc x) := by
  induction xs generalizing initial with
  | nil => cases member
  | cons first xs ih =>
    have split := buildRuns_bind h
    rcases List.mem_cons.mp member with rfl | tail
    · exact ⟨initial, split.1⟩
    · obtain ⟨middle, rest⟩ := split.2
      exact ih middle rest tail

theorem forList_member_runs (xs : List α) (action : α → Build Unit)
    (h : BuildRuns (do for x in xs do action x)) (x : α) (member : x ∈ xs) : BuildRuns (action x) := by
  have loop : BuildRuns (xs.foldlM (fun (_ : Unit) x => action x) ()) := by
    simpa using h
  obtain ⟨acc, executed⟩ := foldlM_member_runs xs (fun (_ : Unit) x => action x) () loop x member
  exact executed

theorem bufferPart_not_private (ctx : Context) (name : Name) (length : Bool) (dst : Arm64.Reg)
    (h : BuildRuns (bufferPart ctx name length dst)) : name ≠ ctx.program.entry.frameArea := by
  intro same
  have failed : bufferPart ctx name length dst = throw (.unsupported "executable access to private frame arena") := by
    simp only [bufferPart, same, beq_self_eq_true, ite_true]
    funext input
    rfl
  rw [failed] at h
  exact not_buildRuns_error _ h

theorem prepareArgument_not_private (ctx : Context) (callee : FunctionFrame) (param : Param)
    (arg : CallArg) (h : BuildRuns (prepareArgument ctx callee param arg)) : NoPrivateArg ctx.program arg := by
  cases param <;> cases arg <;> try trivial
  all_goals try exact False.elim (not_buildRuns_error _ h)
  case buffer.buffer spec actual =>
    unfold prepareArgument at h
    obtain ⟨target, _, tail⟩ := buildRuns_lift h
    exact bufferPart_not_private ctx actual false 0 (buildRuns_head tail)

theorem call_not_private (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (h : BuildRuns (call ctx path continuation destinations callee args)) :
    NoPrivateArgs ctx.program args := by
  unfold call at h
  obtain ⟨fn, _, tail⟩ := buildRuns_lift h
  obtain ⟨frame, _, tail⟩ := buildRuns_lift tail
  cases arity : (fn.params.length != args.length || destinations.length != frame.results.length) with
  | true =>
    have tail : BuildRuns (throw (.invalidProgram "call arity") : Build Unit) := by
      exact buildRuns_head (by simpa only [arity, ite_true] using tail)
    exact False.elim (not_buildRuns_error _ tail)
  | false =>
    have lengths : args.length ≤ fn.params.length := by
      have eq := (Bool.or_eq_false_iff.mp arity).1
      have eq : fn.params.length = args.length := by simpa using eq
      omega
    simp only [arity, Bool.false_eq_true, ite_false] at tail
    obtain ⟨_, tail⟩ := buildRuns_tail tail
    have loop := buildRuns_head tail
    intro arg member
    have inZip : arg ∈ (fn.params.zip args).map Prod.snd := by
      rw [List.map_snd_zip lengths]
      exact member
    obtain ⟨pair, pairMember, pairEq⟩ := List.mem_map.mp inZip
    rcases pair with ⟨param, actual⟩
    subst arg
    have prepared : BuildRuns (prepareArgument ctx frame param actual) :=
      forList_member_runs (fn.params.zip args) (fun pair => prepareArgument ctx frame pair.1 pair.2)
        (by simpa using loop) (param, actual) pairMember
    exact prepareArgument_not_private ctx frame param actual prepared

#print axioms call_not_private

end Validator.Lower.FragmentV1.Simulation.Frames
