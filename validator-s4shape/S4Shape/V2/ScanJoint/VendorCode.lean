import S4Shape.V2.ScanJoint.IdentifierCode

-- @ref LLP 0002.003#118-s4-the-route — certify the actual scalar blocks around the vendor call without assuming its unchanged body is a refinement.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.IdentPunct (pickFirst pickSecond pickPrep pickYes pickNo)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def vendorPair (variant : Bool) := pickFirst (vendor variant)
def vendorChoice (variant : Bool) := pickFirst (vendorPair variant)
def vendorCopy (variant : Bool) := pickSecond (vendorPair variant)
def vendorAssign (variant : Bool) := pickSecond (vendor variant)
def vendorPrep (variant : Bool) := pickPrep (vendorChoice variant)
def vendorYes (variant : Bool) := pickYes (vendorChoice variant)
def vendorNo (variant : Bool) := pickNo (vendorChoice variant)
def vendorArgs (variant : Bool) := pickFirst (vendorYes variant)
def vendorCallTail (variant : Bool) := pickSecond (vendorYes variant)
def vendorCall (variant : Bool) := pickFirst (vendorCallTail variant)
def vendorResult (variant : Bool) := pickSecond (vendorCallTail variant)
def vendorCondition (variant : Bool) : Expr :=
  if variant then .binary .eq .unsigned (.local "c@1484") (.lit (u8 45))
    else .andThen (.lit (.bool true))
      (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37"))

@[simp] theorem vendor_result_decl (variant : Bool) : (locals variant).find? (·.name == "$ifResult35") =
    some ⟨"$ifResult35",.int .w64 .unsigned .size,"$ifResult35"⟩ := by cases variant <;> rfl
@[simp] theorem vendor_value_decl (variant : Bool) : (locals variant).find? (·.name == "vendor@1684") =
    some ⟨"vendor@1684",.int .w64 .unsigned .size,"vendor@1684"⟩ := by cases variant <;> rfl
@[simp] theorem vendor_kind_decl (variant : Bool) : (locals variant).find? (·.name == "kind@1773") =
    some ⟨"kind@1773",.int .w32 .unsigned .machine,"kind@1773"⟩ := by cases variant <;> rfl

theorem vendor_shape (variant : Bool) : vendor variant =
    .seq (.seq (vendorChoice variant) (vendorCopy variant)) (vendorAssign variant) := by cases variant <;> rfl
theorem vendor_choice_shape (variant : Bool) : vendorChoice variant =
    .ite (vendorPrep variant) (vendorCondition variant) (vendorYes variant) (vendorNo variant) := by cases variant <;> rfl
theorem vendor_yes_shape (variant : Bool) : vendorYes variant =
    .seq (vendorArgs variant) (vendorCallTail variant) := by cases variant <;> rfl
theorem vendor_call_tail_shape (variant : Bool) : vendorCallTail variant =
    .seq (vendorCall variant) (vendorResult variant) := by cases variant <;> rfl

theorem vendor_prep_certificate (variant : Bool) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",u8 45)] (vendorPrep variant) =
      .ok (out,none) ∧ Symbolic.eval out noLengths (vendorCondition variant) = .ok (.bool true) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.vendor_prep_exec
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.vendorPrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.vendorPrep_shape]) _).trans run
  · exact ⟨[("c@1484",u8 45)],rfl,rfl⟩

theorem vendor_args_certificate (variant : Bool) (cursor finish : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [("i@1393",u64 cursor),("end@1289",u64 finish)] (vendorArgs variant) = .ok (out,none) ∧
      ∀ nv ∈ (if variant then [("i@1393",u64 cursor),("end@1289",u64 finish)]
        else [("$callArgument38",u64 cursor),("$callArgument39",u64 finish)]),
        Symbolic.read out nv.1 = .ok nv.2 := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.vendor_args_exec cursor finish
    refine ⟨out,?_,reads⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.vendorArgs
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.vendorArgs_shape]) _).trans run
  · refine ⟨_,rfl,?_⟩
    intro nv member
    simp only [Bool.true_eq,ite_true,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> rfl

def vendorResultInput (value : Nat) : Symbolic.Env := [("$callResult40",u64 value)]
def vendorResultOutput (value : Nat) : Symbolic.Env :=
  ("$ifResult35",u64 value)::vendorResultInput value

theorem vendor_result_certificate (variant : Bool) (value : Nat) :
    Symbolic.exec (locals variant) routeKeep noLengths (vendorResultInput value) (vendorResult variant) =
      .ok (vendorResultOutput value,none) := by
  cases variant <;>
    change Symbolic.exec _ _ _ _ (.assign "$ifResult35" (.local "$callResult40")) = _
  all_goals simp [Symbolic.exec,Symbolic.eval,vendorResultInput,vendorResultOutput,routeKeep,
    Scan.scanKeep,Scan.scanReadonly,Symbolic.read,List.find?,Option.toExcept,u64,Ty.accepts,
    show (Width.w64 == Width.w64) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem vendor_copy_certificate (variant : Bool) (value : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("$ifResult35",u64 value)]
      (vendorCopy variant) = .ok (out,none) ∧
      Symbolic.read out (if variant then "$ifResult35" else "$initializer41") = .ok (u64 value) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.vendor_copy_exec value
    refine ⟨out,?_,reads ("$initializer41",u64 value) (by simp)⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.vendorCopy
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.vendorCopy_shape]) _).trans run
  · exact ⟨_,rfl,rfl⟩

theorem vendor_assign_certificate (variant : Bool) (value : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [(if variant then "$ifResult35" else "$initializer41",u64 value)]
      (vendorAssign variant) = .ok (out,none) ∧
      ∀ nv ∈ [("vendor@1684",u64 value),("kind@1773",u32 0)], Symbolic.read out nv.1 = .ok nv.2 := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.vendor_assign_exec value
    refine ⟨out,?_,reads⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.vendorAssign
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.vendorAssign_shape]) _).trans run
  · refine ⟨_,(by
      change Symbolic.exec _ _ _ _ (.seq (.assign "vendor@1684" (.local "$ifResult35"))
        (.seq .skip (.assign "kind@1773" (.lit (u32 0))))) = _
      simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,routeKeep,
        Scan.scanKeep,Scan.scanReadonly,u64,u32,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w32 == Width.w32) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl),?_⟩
    intro nv member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> simp [Symbolic.read,List.find?,Option.toExcept,u64,u32,Width.bits]

#print axioms vendor_prep_certificate
#print axioms vendor_args_certificate
#print axioms vendor_result_certificate
#print axioms vendor_copy_certificate
#print axioms vendor_assign_certificate
end S4Shape.V2.ScanJoint.Identifier
