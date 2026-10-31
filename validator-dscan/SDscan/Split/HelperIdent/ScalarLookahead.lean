import SDscan.Split.HelperIdent.ScalarSetup
import SDscan.Split.HelperIdent.ReloadsFields
import SDscan.Split.HelperIdent.Alpha

/-! [inferred] The scalar hyphen arm calls the actual unchanged byte-at
callee, then reloads the saved cursor, bound and lookahead result.
-- @ref LLP 0002.003#34-producers — compose exact scalar call machinery at separate physical sites.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def scalarCall : Instr := one_target_instruction% 1865

theorem scalar_call_fields (s : Arm64.State) :
    (Arm64.exec scalarCall s).x 6 = s.x 6 ∧
    (Arm64.exec scalarCall s).mem = s.mem ∧
    (Arm64.exec scalarCall s).x 30 = s.pc+(4#64) ∧
    (Arm64.exec scalarCall s).pc = s.pc-(2392#64) := by
  have form : scalarCall = .branch true (-(2392#64)) := by decide +kernel
  rw [form]
  simp [Arm64.exec,State.writeX,BitVec.reduceToNat,BitVec.sub_eq_add_neg,
    show (6 : Fin 31).val = 6 from rfl,show (30 : Fin 31).val = 30 from rfl]

def scalarAtEntry (s : Arm64.State) : Arm64.State := Arm64.exec scalarCall (Lower.execList scalarSetup s)
def scalarLookCode (s : Arm64.State) : List Instr :=
  scalarSetup++[scalarCall]++atPath (atInside (scalarAtEntry s))++sourceSlice 38 4

theorem scalar_look_aux (s prepared called returned : Arm64.State)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (setupEq : Lower.execList scalarSetup s = prepared)
    (callEq : Arm64.exec scalarCall prepared = called)
    (returnEq : Lower.execList (atPath (atInside called)) called = returned)
    (separate : (atIndex called).toNat < (atCapacity called).toNat →
      ∀ j, j < 8 → atSource called+atIndex called ≠ called.x 6+(2808#64)+BitVec.ofNat 64 j) :
    (Lower.execList (sourceSlice 38 4) returned).x 6 = s.x 6 ∧
    (Lower.execList (sourceSlice 38 4) returned).x 10 = s.x 10 ∧
    (Lower.execList (sourceSlice 38 4) returned).x 11 = s.x 11 ∧
    (Lower.execList (sourceSlice 38 4) returned).x 13 = atResult called ∧
    (Lower.execList (sourceSlice 38 4) returned).pc = s.pc+(64#64) := by
  have setup := scalar_setup_fields s nowrap
  rw [setupEq] at setup
  simp only [Nat.reduceMul,BitVec.ofNat_eq_ofNat] at setup
  have call := scalar_call_fields prepared
  rw [callEq] at call
  have base : called.x 6 = s.x 6 := call.1.trans setup.1
  have callWrap : (called.x 6).toNat+25904 ≤ 2^64 := by rw [base]; exact nowrap
  have result := at_homes called callWrap separate
  rw [returnEq] at result
  have returnBase : returned.x 6 = s.x 6 := result.1.trans base
  have reload := reloads_fields returned (by rw [returnBase]; exact nowrap)
  refine ⟨reload.1.trans returnBase,?_,?_,?_,?_⟩
  · rw [reload.2.1,result.1,result.2.2.1,call.1,call.2.1]
    simpa only [setup.1] using setup.2.2.2.2.2.2.2
  · rw [reload.2.2.1,result.1,result.2.2.2,call.1,call.2.1]
    simpa only [setup.1] using setup.2.2.2.2.2.2.1
  · rw [reload.2.2.2,result.1,result.2.1]
  · have ret := (at_summary called callWrap separate).2.2
    rw [returnEq] at ret
    have pcSetup : prepared.pc = s.pc+(44#64) := by
      rw [←setupEq]
      exact Recipe.linear_pc scalarSetup s (by decide +kernel)
    have size : (sourceSlice 38 4).length = 4 := by decide +kernel
    rw [Recipe.linear_pc (sourceSlice 38 4) returned (by decide +kernel),size,ret,call.2.2.1,pcSetup]
    bv_omega

theorem scalar_look_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (separate : (atIndex (scalarAtEntry s)).toNat < (atCapacity (scalarAtEntry s)).toNat →
      ∀ j, j < 8 → atSource (scalarAtEntry s)+atIndex (scalarAtEntry s) ≠
        (scalarAtEntry s).x 6+(2808#64)+BitVec.ofNat 64 j) :
    (Lower.execList (scalarLookCode s) s).x 6 = s.x 6 ∧
    (Lower.execList (scalarLookCode s) s).x 10 = s.x 10 ∧
    (Lower.execList (scalarLookCode s) s).x 11 = s.x 11 ∧
    (Lower.execList (scalarLookCode s) s).x 13 = atResult (scalarAtEntry s) ∧
    (Lower.execList (scalarLookCode s) s).pc = s.pc+(64#64) := by
  unfold scalarLookCode
  rw [Lower.execList_append,Lower.execList_append,Lower.execList_append]
  exact scalar_look_aux s (Lower.execList scalarSetup s) (scalarAtEntry s)
    (Lower.execList (atPath (atInside (scalarAtEntry s))) (scalarAtEntry s)) nowrap rfl rfl rfl separate

theorem scalar_at_arguments_aux (s prepared called : Arm64.State)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (setupEq : Lower.execList scalarSetup s = prepared)
    (callEq : Arm64.exec scalarCall prepared = called) :
    called.x 6 = s.x 6 ∧ atIndex called = s.x 11+(1#64) ∧
    atSource called = s.mem.readLE (s.x 6+(8424#64)) 8 ∧
    atCapacity called = s.mem.readLE (s.x 6+(8432#64)) 8 := by
  have setup := scalar_setup_fields s nowrap
  rw [setupEq] at setup
  simp only [Nat.reduceMul,BitVec.ofNat_eq_ofNat] at setup
  have call := scalar_call_fields prepared
  rw [callEq] at call
  refine ⟨call.1.trans setup.1,?_,?_,?_⟩
  · change called.mem.readLE (called.x 6+(2224#64)) 8 = _
    rw [call.1,call.2.1]
    exact setup.2.2.2.1
  · change called.mem.readLE (called.x 6+(2272#64)) 8 = _
    rw [call.1,call.2.1]
    exact setup.2.2.2.2.1
  · change called.mem.readLE (called.x 6+(2280#64)) 8 = _
    rw [call.1,call.2.1]
    exact setup.2.2.2.2.2.1

theorem scalar_at_arguments (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (scalarAtEntry s).x 6 = s.x 6 ∧ atIndex (scalarAtEntry s) = s.x 11+(1#64) ∧
    atSource (scalarAtEntry s) = s.mem.readLE (s.x 6+(8424#64)) 8 ∧
    atCapacity (scalarAtEntry s) = s.mem.readLE (s.x 6+(8432#64)) 8 :=
  scalar_at_arguments_aux s (Lower.execList scalarSetup s) (scalarAtEntry s) nowrap rfl rfl

#print axioms scalar_look_fields
end SDscan.Split.HelperIdent
