import SDscan.Split.HelperIdent.ScalarChecks
import Validator.Showcase.BodyProof

/-! [inferred] Connect scalar lookahead to the same padded source byte used
by the overlapping vector classifier, with no local source-safety premise.
-- @ref LLP 0002.003#34-producers — compare both implementations using the actual next byte.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure ScalarLookResult (run : Run 0) (s : FragmentV1Machine.State) : Prop where
  located : Word.Located SShape.shapedImage (scalarLookCode s.machine) s
  base : (Word.execute (scalarLookCode s.machine) s).machine.x 6 = s.machine.x 6
  limit : (Word.execute (scalarLookCode s.machine) s).machine.x 10 = s.machine.x 10
  cursor : (Word.execute (scalarLookCode s.machine) s).machine.x 11 = s.machine.x 11
  byte : (Word.execute (scalarLookCode s.machine) s).machine.x 13 =
    (byteAt s.machine.mem run.a.source ((s.machine.x 11).toNat+1)).setWidth 64
  pc : (Word.execute (scalarLookCode s.machine) s).machine.pc = s.entry.input.imageBase+(7480#64)

theorem scalar_look_value (run : Run 0) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames)
    (descriptor : s.machine.mem.readLE (s.machine.x 6+(8424#64)) 8 = run.a.source)
    (capacity : s.machine.mem.readLE (s.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (bound : (s.machine.x 11).toNat ≤ run.a.n)
    (pc : s.machine.pc = s.entry.input.imageBase+(7416#64)) : ScalarLookResult run s := by
  have nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64 := by rw [base]; exact run.entry.frameNoWrap
  have small : run.a.n+64 < 2^64 := by
    have size := run.contract.1
    change run.a.n ≤ 16777214 at size
    omega
  let called := scalarAtEntry s.machine
  have args := scalar_at_arguments s.machine nowrap
  have calledBase : called.x 6 = run.a.frames := args.1.trans base
  have calledSource : atSource called = run.a.source := args.2.2.1.trans descriptor
  have calledCapacity : atCapacity called = BitVec.ofNat 64 (run.a.n+64) := args.2.2.2.trans capacity
  have separate := at_separate run called calledBase calledSource calledCapacity
  have located := scalar_look_located s nowrap separate pc
  have front : Word.Located SShape.shapedImage (scalarSetup++[scalarCall]) s := by
    have parts := located
    unfold scalarLookCode at parts
    rw [Word.located_append,Word.located_append,Word.located_append] at parts
    exact (Word.located_append _ _ _ _).mpr parts.1.1
  let calledWord := Word.execute (scalarSetup++[scalarCall]) s
  have calledRaw : calledWord.machine = called := by
    rw [Word.execute_machine,Lower.execList_append]
    rfl
  have input := frameOnly_input run (scalarSetup++[scalarCall]) s base (by decide +kernel)
    (source_reserved _ s front) ((s.machine.x 11).toNat+1) (by omega)
  have argument : atIndex called = BitVec.ofNat 64 ((s.machine.x 11).toNat+1) := by
    rw [args.2.1,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have inside : (atIndex called).toNat < (atCapacity called).toNat := by
    rw [argument,calledCapacity,BitVec.toNat_ofNat,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (by omega : (s.machine.x 11).toNat+1 < 2^64),Nat.mod_eq_of_lt small]
    omega
  have value : atResult called = (byteAt s.machine.mem run.a.source ((s.machine.x 11).toNat+1)).setWidth 64 := by
    rw [atResult,if_pos inside,calledSource,argument,IdentStep.load_byte]
    rw [←calledRaw]
    exact congrArg (fun b : Byte => b.setWidth 64) input
  have fields := scalar_look_fields s.machine nowrap separate
  refine ⟨located,?_,?_,?_,?_,?_⟩
  · rw [Word.execute_machine]; exact fields.1
  · rw [Word.execute_machine]; exact fields.2.1
  · rw [Word.execute_machine]; exact fields.2.2.1
  · rw [Word.execute_machine,fields.2.2.2.1]
    exact value
  · rw [Word.execute_machine,fields.2.2.2.2,pc]
    bv_omega

#print axioms scalar_look_value
end SDscan.Split.HelperIdent
