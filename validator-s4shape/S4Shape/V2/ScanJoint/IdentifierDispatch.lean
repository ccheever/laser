import S4Shape.V2.ScanJoint.VendorCode

-- @ref LLP 0002.003#118-s4-the-route — prove that the two actual identifier selectors make the same choice after vendor setup.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.IdentPunct (pickPrep pickYes pickNo identifierFlag)
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def routePrep (variant : Bool) := pickPrep (route variant)
def routeTest (variant : Bool) : Expr := match route variant with
  | .ite _ cond _ _ => cond | _ => .lit (.bool false)
def identifierArm (variant : Bool) := pickYes (route variant)
def nonIdentifier (variant : Bool) := pickNo (route variant)

theorem route_shape (variant : Bool) : route variant =
    .ite (routePrep variant) (routeTest variant) (identifierArm variant) (nonIdentifier variant) := by
  cases variant <;> rfl

theorem route_test_shape (variant : Bool) : routeTest variant =
    if variant then .orElse
      (.orElse (.orElse
        (.andThen (.binary .ge .unsigned (.local "c@1484") (.lit (u8 65)))
          (.binary .le .unsigned (.local "c@1484") (.lit (u8 90))))
        (.andThen (.binary .ge .unsigned (.local "c@1484") (.lit (u8 97)))
          (.binary .le .unsigned (.local "c@1484") (.lit (u8 122)))))
        (.binary .eq .unsigned (.local "c@1484") (.lit (u8 95))))
      (.binary .gt .unsigned (.local "vendor@1684") (.local "i@1393"))
    else .local "$shortCircuitResult63" := by cases variant <;> rfl

theorem byte_ge_eval (x y : BitVec 8) :
    evalBinary .ge .unsigned (.bits .w8 x) (.bits .w8 y) = .ok (.bool (x.toNat ≥ y.toNat)) :=
  unsigned_ge .w8 x y
theorem byte_le_eval (x y : BitVec 8) :
    evalBinary .le .unsigned (.bits .w8 x) (.bits .w8 y) = .ok (.bool (x.toNat ≤ y.toNat)) :=
  unsigned_le .w8 x y
theorem size_gt_eval (x y : BitVec 64) :
    evalBinary .gt .unsigned (.bits .w64 x) (.bits .w64 y) = .ok (.bool (x.toNat > y.toNat)) :=
  unsigned_gt .w64 x y

def dispatchInput (byte : BitVec 8) (vendor cursor : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("vendor@1684",u64 vendor),("i@1393",u64 cursor)]

theorem literal_route_test (byte : BitVec 8) (vendor cursor : Nat)
    (vendorBound : vendor < 2^64) (cursorBound : cursor < 2^64) :
    Symbolic.eval (dispatchInput byte vendor cursor) noLengths (routeTest true) =
      .ok (.bool (identifierFlag byte vendor cursor)) := by
  rw [route_test_shape]
  have eq95 : byte = 95#8 ↔ byte.toNat = 95 := ScanSplit.IdentPunct.byte_eq byte 95 (by decide)
  by_cases h0 : 65 ≤ byte.toNat <;> by_cases h1 : byte.toNat ≤ 90 <;>
    by_cases h2 : 97 ≤ byte.toNat <;> by_cases h3 : byte.toNat ≤ 122 <;>
    by_cases h4 : byte.toNat = 95 <;> by_cases h5 : vendor > cursor
  all_goals try omega
  all_goals simp [dispatchInput,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
    byte_ge_eval,byte_le_eval,byte_eq_eval,size_gt_eval,identifierFlag,letterByte,
    u8,u64,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt vendorBound,Nat.mod_eq_of_lt cursorBound,
    show (65#8).toNat = 65 from rfl,show (90#8).toNat = 90 from rfl,
    show (97#8).toNat = 97 from rfl,show (122#8).toNat = 122 from rfl,
    eq95,h0,h1,h2,h3,h4,h5,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

def dispatchKeep := routeKeep ++ ["vendor@1684","kind@1773"]

theorem dispatch_certificate (variant : Bool) (byte : BitVec 8) (vendor cursor : Nat)
    (vendorBound : vendor < 2^64) (cursorBound : cursor < 2^64) :
    ∃ out, Symbolic.exec (locals variant) dispatchKeep noLengths (dispatchInput byte vendor cursor)
      (routePrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (routeTest variant) = .ok (.bool (identifierFlag byte vendor cursor)) := by
  cases variant
  · obtain ⟨out,run,reads⟩ := ScanSplit.IdentPunct.identifier_test_exec byte vendor cursor vendorBound cursorBound
    refine ⟨out,?_,?_⟩
    · exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610","vendor@1684","kind@1773"] Scan.scanKeep
        LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.identifierPrep
        (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.identifierPrep_shape]) _).trans run
    · exact reads ("$shortCircuitResult63",.bool (identifierFlag byte vendor cursor)) (by simp)
  · exact ⟨dispatchInput byte vendor cursor,rfl,literal_route_test byte vendor cursor vendorBound cursorBound⟩

#print axioms literal_route_test
#print axioms dispatch_certificate
end S4Shape.V2.ScanJoint.Identifier
