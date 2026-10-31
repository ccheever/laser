import SDscan.Split.HelperIdent.Terminal
import SDscan.Split.HelperIdent.GateZero

/-! [inferred] The whole actual source trace transfers by its decreasing
remaining instruction count. Caller macros and byte-at calls consume actual
source prefixes; ordinary words use checked control, liveness and scopes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep one located safe target execution throughout assembly.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem list_length_induction {α : Type} {motive : List α → Prop} (xs : List α)
    (step : ∀ ys, (∀ zs, zs.length < ys.length → motive zs) → motive ys) : motive xs := by
  have work : ∀ n, ∀ ys : List α, ys.length = n → motive ys := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro ys length
      apply step ys
      intro zs shorter
      exact ih zs.length (by omega) zs rfl
  exact work xs.length xs rfl

def GateTransfer : Prop := ∀ (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State),
  Pair run 2127 source target → Tail run code source →
  ∃ left right rest point, GateTransferResult run code source target left right rest point

structure TraceResult (run : Run 0) (code right : List Instr) (source target : FragmentV1Machine.State) : Prop where
  located : Word.Located localImage right target
  safe : Word.Safe right target
  exited : Exited run (Word.execute code source) (Word.execute right target)

 theorem tail_one (run : Run 0) (i : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (tail : Tail run (i::rest) source) : Tail run rest (Word.exec i source) := by
  obtain ⟨suffix,split,next,_⟩ := Tail.consume run (i::rest) [i] source tail ⟨tail.located.1,trivial⟩
  have equal : rest = suffix := (List.cons.inj split).2
  subst suffix
  simpa only [word_singleton] using next

 theorem trace_of_gate (gateProof : GateTransfer) (run : Run 0) (code : List Instr)
    (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target) (tail : Tail run code source) :
    ∃ right, TraceResult run code right source target := by
  induction code using list_length_induction generalizing index source target with
  | _ code ih =>
    by_cases atGate : gate index = true
    · have equal : index = 2127 := by simpa only [gate,beq_iff_eq] using atGate
      subst index
      obtain ⟨left,right,rest,point,transfer⟩ := gateProof run code source target pair tail
      have pointBound : point < 4359 := by have := transfer.join; simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at this; rcases this with rfl | rfl <;> decide
      have pointReached : (row point).reachable = true := by have := transfer.join; simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at this; rcases this with rfl | rfl <;> decide +kernel
      obtain ⟨finish,result⟩ := ih rest transfer.shorter point pointBound pointReached _ _ transfer.pair transfer.sourceTail
      refine ⟨right++finish,(Word.located_append _ _ _ _).mpr ⟨transfer.targetLocated,result.located⟩,
        (Word.safe_append _ _ _).mpr ⟨transfer.targetSafe,result.safe⟩,?_⟩
      rw [transfer.split,Word.execute_append,Word.execute_append]
      exact result.exited
    · have notGate : gate index = false := Bool.eq_false_iff.mpr atGate
      by_cases called : atCall index = true
      · obtain ⟨rest,execution,next,shorter⟩ := at_call_transfer run index bound reached code source target pair tail notGate called
        have successor := at_next index (facts index bound reached) notGate called
        have edge := (facts index bound reached).edges (index+1) successor
        obtain ⟨finish,result⟩ := ih rest shorter (index+1) edge.1 edge.2.1 _ _ next execution.sourceTail
        refine ⟨atCallCode index target++finish,(Word.located_append _ _ _ _).mpr ⟨execution.targetLocated,result.located⟩,
          (Word.safe_append _ _ _).mpr ⟨execution.targetSafe,result.safe⟩,?_⟩
        rw [execution.split,Word.execute_append,Word.execute_append]
        exact result.exited
      · have notAt : atCall index = false := Bool.eq_false_iff.mpr called
        cases code with
        | nil => exact False.elim (Typing.host_outside run index bound (pair.sourcePC.symm.trans tail.returned))
        | cons i rest =>
          have typed := tail_current run index bound (i::rest) source target pair tail
          have literal := Typing.current _ index source typed i tail.located.1
          cases rest with
          | nil =>
            have result := terminal run index bound reached i source target pair tail
            exact ⟨[i],result.1,result.2.1,result.2.2⟩
          | cons next rest =>
            let after := Word.exec i source
            have nextTail := tail_one run i (next::rest) source tail
            obtain ⟨point,pointTyped,_literal,_rest⟩ := nextTail.typed
            have pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point) := by rw [literal]; exact pointTyped.pc
            have successor := ordinary_successor run index point source typed pointTyped.bound pc (facts index bound reached) notGate notAt
            have edge := (facts index bound reached).edges point successor
            have transfer := ordinary_step run index point bound reached source target pair notGate notAt
              (by rw [literal]; exact tail.frame.1) (by rw [literal]; exact tail.reads.1) (by rw [literal]; exact tail.safe.1) successor pc
            rw [literal] at transfer
            obtain ⟨finish,result⟩ := ih (next::rest) (by simp) point edge.1 edge.2.1 _ _ transfer.1 nextTail
            refine ⟨i::finish,⟨transfer.2.2.1,result.located⟩,⟨transfer.2.1.1,result.safe⟩,?_⟩
            exact result.exited

#print axioms trace_of_gate
end SDscan.Split.HelperIdent.Contextual
