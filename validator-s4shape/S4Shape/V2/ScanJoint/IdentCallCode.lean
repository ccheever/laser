import S4Shape.V2.ScanJoint.IdentCode

-- @ref LLP 0002.003#118-s4-the-route — actual scalar argument and result blocks around the changed ident_end call.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem ident_args_certificate (variant : Bool) (cursor finish : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [("i@1393",u64 cursor),("end@1289",u64 finish)] (identArgs variant) = .ok (out,none) ∧
      ∀ nv ∈ (if variant then [("i@1393",u64 cursor),("end@1289",u64 finish)]
        else [("$callArgument69",u64 cursor),("$callArgument70",u64 finish)]),
        Symbolic.read out nv.1 = .ok nv.2 := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.identifier_args_exec cursor finish
    refine ⟨out,?_,reads⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.identifierArgs
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.identifierArgs_shape]) _).trans run
  · refine ⟨_,rfl,?_⟩
    intro nv member
    simp only [Bool.true_eq,ite_true,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> rfl

theorem ident_result_certificate (variant : Bool) (value : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [("$callResult71",u64 value)] (identResult variant) = .ok (out,none) ∧
      Symbolic.read out "$ifResult66" = .ok (u64 value) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.identifier_result_exec value
    refine ⟨out,?_,reads ("$ifResult66",u64 value) (by simp)⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.identifierResult
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.identifierResult_shape]) _).trans run
  · have decl : (locals true).find? (·.name == "$ifResult66") =
        some ⟨"$ifResult66",.int .w64 .unsigned .size,"$ifResult66"⟩ := rfl
    refine ⟨[("$ifResult66",u64 value),("$callResult71",u64 value)],?_,rfl⟩
    · change Symbolic.exec _ _ _ _ (.assign "$ifResult66" (.local "$callResult71")) = _
      simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,routeKeep,
        Scan.scanKeep,Scan.scanReadonly,u64,decl,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl

theorem ident_copy_certificate (variant : Bool) (value : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("$ifResult66",u64 value)]
      (identCopy variant) = .ok (out,none) ∧
      Symbolic.read out (if variant then "$ifResult66" else "$assignmentRhs72") = .ok (u64 value) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.identifier_copy_exec value
    refine ⟨out,?_,reads ("$assignmentRhs72",u64 value) (by simp)⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.identifierCopy
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.identifierCopy_shape]) _).trans run
  · exact ⟨_,rfl,rfl⟩

#print axioms ident_args_certificate
#print axioms ident_result_certificate
#print axioms ident_copy_certificate
end S4Shape.V2.ScanJoint.Identifier
