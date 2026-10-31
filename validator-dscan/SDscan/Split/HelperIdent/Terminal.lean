import SDscan.Split.HelperIdent.TerminalControl

/-! [inferred] Root RET preserves the live observation and ABI register
interface while leaving ordinary bytes and initialization ghosts paired.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — match one actual final state.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure Exited (run : Run 0) (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = run.target.machine.x 30
  targetPC : target.machine.pc = run.target.machine.x 30
  memory : SPromote.MemoryFrame.EqualOn (Common run.a) source target
  registers : ∀ q : Fin 31, q.val ∈ exitLive → source.machine.x q = target.machine.x q

 theorem terminal (run : Run 0) (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (i : Instr) (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (tail : Tail run [i] source) :
    Word.Located localImage [i] target ∧ Word.Safe [i] target ∧ Exited run (Word.exec i source) (Word.exec i target) := by
  have typed := tail_current run index bound [i] source target pair tail
  have literal := Typing.current _ index source typed i tail.located.1
  have returned : (Arm64.exec (Typing.instruction index) source.machine).pc = run.target.machine.x 30 := by
    rw [literal]
    exact tail.returned
  have equal := Typing.typed_exit run index source typed returned
  subst index
  have ret : Typing.instruction 1062 = .branchReg 30 true := by decide +kernel
  have ir : i = .branchReg 30 true := literal.symm.trans ret
  have exit : ∀ q ∈ exitLive, q ∈ (row 1062).live := by decide +kernel
  have same (q : Fin 31) (member : q.val ∈ exitLive) : source.machine.x q = target.machine.x q := register run 1062 source target pair q (exit q.val member)
  refine ⟨?_,?_,tail.returned,?_,?_,?_⟩
  · rw [←literal]
    exact ordinary_located run 1062 bound reached source target pair
  · rw [ir]
    exact noAccess_safe _ rfl target
  · rw [ir]
    change target.machine.x 30 = _
    have returned' := tail.returned
    rw [ir] at returned'
    change source.machine.x 30 = _ at returned'
    exact (same 30 (by decide)).symm.trans returned'
  · rw [ir]
    exact SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory
      (SPromote.MemoryFrame.no_stores _ _ source rfl) (SPromote.MemoryFrame.no_stores _ _ target rfl)
  · intro q member
    rw [ir]
    exact same q member

#print axioms terminal
end SDscan.Split.HelperIdent.Contextual
