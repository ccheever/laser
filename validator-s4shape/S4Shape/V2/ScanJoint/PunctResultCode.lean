import S4Shape.V2.ScanJoint.PunctRead
import Validator.Showcase.LexerCore.ScanIdentPunct.PunctResult

-- @ref LLP 0002.003#118-s4-the-route — literal punctuation result, kind and refusal-test certificates.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.IdentPunct (pickFirst pickSecond pickPrep pickYes pickNo)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def punctKind (variant : Bool) := pickFirst (punctCheckPair variant)
def punctCheck (variant : Bool) := pickSecond (punctCheckPair variant)
def punctCheckPrep (variant : Bool) := pickPrep (punctCheck variant)
def punctRefuse (variant : Bool) := pickYes (punctCheck variant)
def punctOk (variant : Bool) := pickNo (punctCheck variant)
def punctTest (variant : Bool) : Expr := if variant then
  .binary .eq .unsigned (.local "kind@1773") (.lit (u32 0)) else
  .andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft379") (.local "$equalityRight380"))

theorem punct_check_shape (variant : Bool) : punctCheck variant =
    .ite (punctCheckPrep variant) (punctTest variant) (punctRefuse variant) (punctOk variant) := by cases variant <;> rfl

theorem punct_result_certificate (variant : Bool) (code : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("$callResult377",u32 code)]
      (punctResult variant) = .ok (out,none) ∧
      Symbolic.read out (if variant then "$callResult377" else "$assignmentRhs378") = .ok (u32 code) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.punct_result_exec code
    refine ⟨out,?_,reads ("$assignmentRhs378",u32 code) (by simp)⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.punctResult
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.punctResult_shape]) _).trans run
  · exact ⟨_,rfl,rfl⟩

theorem punct_kind_certificate (variant : Bool) (code : Nat) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths
      [(if variant then "$callResult377" else "$assignmentRhs378",u32 code)] (punctKind variant) = .ok (out,none) ∧
      Symbolic.read out "kind@1773" = .ok (u32 code) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.punct_kind_exec code
    refine ⟨out,?_,reads ("kind@1773",u32 code) (by simp)⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.punctKind
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.punctKind_shape]) _).trans run
  · refine ⟨[("kind@1773",u32 code),("$callResult377",u32 code)],?_,rfl⟩
    change Symbolic.exec _ _ _ _ (.assign "kind@1773" (.local "$callResult377")) = _
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,routeKeep,
      Scan.scanKeep,Scan.scanReadonly,u32,Ty.accepts,
      show (Width.w32 == Width.w32) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_check_certificate (variant : Bool) (code : Nat) (bound : code ≤ 41) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("kind@1773",u32 code)]
      (punctCheckPrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (punctTest variant) = .ok (.bool (decide (code = 0))) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.punct_check_exec code bound
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.punctCheckPrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.punctCheckPrep_shape]) _).trans run
  · refine ⟨[("kind@1773",u32 code)],rfl,?_⟩
    have eq0 : BitVec.ofNat 32 code = (0#32) ↔ code = 0 := by
      rw [← BitVec.toNat_inj]
      simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show code < 2^32 by omega)]
    simp [punctTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,u32,unsigned_eq,bits_beq,eq0,
      Nat.mod_eq_of_lt (show code < 4294967296 by omega),
      Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms punct_result_certificate
#print axioms punct_kind_certificate
#print axioms punct_check_certificate
end S4Shape.V2.ScanJoint.Identifier
