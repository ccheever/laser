/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeControl

/-! [inferred] Descriptor and saved-return types at every real source prefix.
The induction consumes only the actual located safe source list and the proved
store monitor. No fact about the substituted execution is assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover incoming contexts from entry execution.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure At (env : Environment) (index : Nat) (s : FragmentV1Machine.State) : Prop where
  bound : index < 4359
  reached : (row index).reachable = true
  entry : s.entry.input = env.input
  pc : s.machine.pc = env.input.imageBase+BitVec.ofNat 64 (4*index)
  base : s.machine.x 6 = env.input.frames
  registers : Registers env (row index) s.machine
  homes : Homes env s

def TypedPath (env : Environment) : List Instr → FragmentV1Machine.State → Prop
  | [],s => Homes env s
  | i::rest,s => ∃ index, At env index s ∧ instruction index = i ∧ TypedPath env rest (Word.exec i s)

 theorem current (env : Environment) (index : Nat) (s : FragmentV1Machine.State) (typed : At env index s)
    (i : Instr) (located : ∃ j, j < SShape.shapedImage.intentions.length ∧
      SShape.shapedImage.intentions[j]? = some i ∧ s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*j)) :
    instruction index = i := by
  obtain ⟨j,bound,found,pc⟩ := located
  rw [SShape.DecodeFacts.instruction_count] at bound
  rw [typed.entry] at pc
  have same := coordinate_unique env.input.imageBase index j typed.bound bound (typed.pc.symm.trans pc)
  subst j
  have literal := SShape.Lookup.target index typed.bound
  exact Option.some.inj (literal.symm.trans found)

 theorem trace (env : Environment) (code : List Instr) (s : FragmentV1Machine.State) (index : Nat)
    (typed : At env index s) (nowrap : env.input.frames.toNat+25904 ≤ 2^64)
    (host : ∀ j, j < 4359 → env.input.imageBase+BitVec.ofNat 64 (4*j) ≠ env.host)
    (located : Word.Located SShape.shapedImage code s) (safe : Word.Safe code s)
    (scope : WriteScope.Path env.input.frames code s) : TypedPath env code s := by
  induction code generalizing s index with
  | nil => exact typed.homes
  | cons i rest ih =>
    have actual := current env index s typed i located.1
    subst i
    have checked := row_checked index typed.bound typed.reached
    have valid : ∀ pair ∈ (row index).regs, pair.1 < 31 := fun pair member => (checked.2.2.2.1 pair member).1
    have homes := homes_step env s typed.homes nowrap typed.base (row index) typed.registers valid
      (instruction index) checked.2.1 checked.2.2.2.2.1 scope.1
    refine ⟨index,typed,rfl,?_⟩
    cases rest with
    | nil => exact homes
    | cons nextInstruction tail =>
      obtain ⟨point,bound,found,pc⟩ := located.2.1
      rw [SShape.DecodeFacts.instruction_count] at bound
      have nextPC : (Word.exec (instruction index) s).machine.pc = env.input.imageBase+BitVec.ofNat 64 (4*point) := by
        rw [Word.exec_entry,typed.entry] at pc
        exact pc
      have edge := actual_successor env index point typed.bound bound s.machine (instruction index) (row index)
        typed.registers checked.2.2.2.2.2.1
        (fun j member => (checked.2.2.2.2.2.2.2 j (checked.2.2.2.2.2.2.1 j member)).1)
        typed.pc nextPC host
      have member := checked.2.2.2.2.2.2.1 point edge
      have carry := carry_registers env index point typed.bound typed.reached member s
        (after_types env index (instruction index) (row index) s typed.registers typed.homes valid
          typed.base typed.pc checked.2.2.2.2.2.1 checked.1 checked.2.2.1 safe.1)
      have reserved := SShape.shaped_placement.2.2.2.2.2.2.2.2.2.2.1 (instruction index)
        (Word.located_member SShape.shapedImage (instruction index::nextInstruction::tail) s located _ (List.mem_cons_self)) s.machine
      apply ih (Word.exec (instruction index) s) point
        ⟨bound,carry.2.1,typed.entry,nextPC,reserved.2.1.trans typed.base,carry.2.2,homes⟩ located.2 safe.2 scope.2

 theorem suffix (env : Environment) (code head tail : List Instr) (s : FragmentV1Machine.State)
    (typed : TypedPath env code s) (split : code = head++tail) :
    TypedPath env tail (Word.execute head s) := by
  subst code
  induction head generalizing s with
  | nil => exact typed
  | cons i rest ih =>
    obtain ⟨index,reached,actual,next⟩ := typed
    exact ih (Word.exec i s) next

#print axioms trace
#print axioms suffix
end SDscan.Split.Line.ScalarTyping.Typing
