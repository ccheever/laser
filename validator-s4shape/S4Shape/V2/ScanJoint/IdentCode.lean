import S4Shape.V2.ScanJoint.IdentifierDispatch
import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierAtoms

-- @ref LLP 0002.003#118-s4-the-route — certify the scalar blocks surrounding ident_end and the final cursor/kind assignments.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.IdentPunct (pickFirst pickSecond pickPrep pickYes pickNo)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def identPair (variant : Bool) := pickFirst (identifierArm variant)
def identAssign (variant : Bool) := pickSecond (identifierArm variant)
def identChoice (variant : Bool) := pickFirst (identPair variant)
def identCopy (variant : Bool) := pickSecond (identPair variant)
def identPrep (variant : Bool) := pickPrep (identChoice variant)
def identYes (variant : Bool) := pickYes (identChoice variant)
def identNo (variant : Bool) := pickNo (identChoice variant)
def identArgs (variant : Bool) := pickFirst (identNo variant)
def identCallTail (variant : Bool) := pickSecond (identNo variant)
def identCall (variant : Bool) := pickFirst (identCallTail variant)
def identResult (variant : Bool) := pickSecond (identCallTail variant)
def identTest (variant : Bool) : Expr :=
  if variant then .binary .gt .unsigned (.local "vendor@1684") (.local "i@1393")
  else .binary .gt .unsigned (.local "$lhs67") (.local "$rhs68")
def assignKeep := ScanSplit.IdentPunct.postRO ++ ["s@1319.depth"]

theorem ident_choice_shape (variant : Bool) : identChoice variant =
    .ite (identPrep variant) (identTest variant) (identYes variant) (identNo variant) := by cases variant <;> rfl

theorem ident_vendor_certificate (variant : Bool) (vendor cursor : Nat)
    (vb : vendor < 2^64) (cb : cursor < 2^64) (gt : vendor > cursor) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] (identPair variant) = .ok (out,none) ∧
      Symbolic.read out (if variant then "$ifResult66" else "$assignmentRhs72") = .ok (u64 vendor) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.identifier_vendor_exec vendor cursor vb cb gt
    refine ⟨out,?_,reads ("$assignmentRhs72",u64 vendor) (by simp)⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.identifierPair
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.identifierPair_shape,
        ScanSplit.IdentPunct.identifierChoice_shape,ScanSplit.IdentPunct.identifierChoicePrep_shape,
        ScanSplit.IdentPunct.identifierVendor_shape,ScanSplit.IdentPunct.identifierYes_shape,
        ScanSplit.IdentPunct.identifierArgs_shape,ScanSplit.IdentPunct.identifierCallTail_shape,
        ScanSplit.IdentPunct.identifierCall_shape,ScanSplit.IdentPunct.identifierResult_shape,
        ScanSplit.IdentPunct.identifierCopy_shape]) _).trans run
  · have shape : identPair true = .seq
        (.ite (.seq .skip .skip) (identTest true) (identYes true) (identNo true)) .skip := rfl
    have yes : identYes true = .assign "$ifResult66" (.local "vendor@1684") := rfl
    have decl : (locals true).find? (·.name == "$ifResult66") =
        some ⟨"$ifResult66",.int .w64 .unsigned .size,"$ifResult66"⟩ := rfl
    refine ⟨_,(by
      rw [shape,yes]
      simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,identTest,
        routeKeep,Scan.scanKeep,Scan.scanReadonly,u64,size_gt_eval,
        BitVec.toNat_ofNat,Nat.mod_eq_of_lt vb,Nat.mod_eq_of_lt cb,gt,Value.asBool,decl,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl),?_⟩
    simp [Symbolic.read,List.find?,Option.toExcept,u64]

theorem ident_choice_certificate (variant : Bool) (vendor cursor : Nat)
    (vb : vendor < 2^64) (cb : cursor < 2^64) (le : vendor ≤ cursor) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] (identPrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (identTest variant) = .ok (.bool false) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.identifier_choice_exec vendor cursor vb cb le
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.identifierChoicePrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.identifierChoicePrep_shape]) _).trans run
  · refine ⟨_,rfl,?_⟩
    simp [identTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,u64,size_gt_eval,
      BitVec.toNat_ofNat,Nat.mod_eq_of_lt vb,Nat.mod_eq_of_lt cb,show ¬vendor > cursor from by omega,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem ident_assign_certificate (variant : Bool) (value : Nat) :
    ∃ out, Symbolic.exec (locals variant) assignKeep noLengths
      [(if variant then "$ifResult66" else "$assignmentRhs72",u64 value)] (identAssign variant) =
      .ok (out,none) ∧
      ∀ nv ∈ [("i@1393",u64 value),("kind@1773",u32 1)], Symbolic.read out nv.1 = .ok nv.2 := by
  cases variant
  · exact ScanSplit.IdentPunct.identifier_assign_exec value
  · have shape : identAssign true = .seq (.assign "i@1393" (.local "$ifResult66"))
        (.seq .skip (.assign "kind@1773" (.lit (u32 1)))) := rfl
    have cursorDecl : (locals true).find? (·.name == "i@1393") =
        some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := rfl
    refine ⟨_,(by
      rw [shape]
      simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,assignKeep,
        ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly,
        u64,u32,Ty.accepts,cursorDecl,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w32 == Width.w32) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl),?_⟩
    intro nv member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> simp [Symbolic.read,List.find?,Option.toExcept,u64,u32,Width.bits]

#print axioms ident_vendor_certificate
#print axioms ident_choice_certificate
#print axioms ident_assign_certificate
end S4Shape.V2.ScanJoint.Identifier
