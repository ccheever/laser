import S4Shape.V2.ScanJoint.ControlStep
import S4Shape.V2.Scan.Loaded
import Validator.Showcase.LexerCore.ScanIdentPunct.VendorAtoms

-- @ref LLP 0002.003#118-s4-the-route — literal certificates for the identifier route's scalar preparations, with calls left at their actual sites.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic ScanValues
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem byte_eq_eval (x y : BitVec 8) :
    evalBinary .eq .unsigned (.bits .w8 x) (.bits .w8 y) = .ok (.bool (x == y)) :=
  unsigned_eq .w8 x y

def locals (variant : Bool) := if variant then shapeScan.locals else LaserFragment.fn_934.locals
def code (variant : Bool) (path : String) : Stmt :=
  subtree (if variant then shapeScan.body else LaserFragment.fn_934.body) path.toList

def frontRest (variant : Bool) : Stmt := code variant "RLBLLR"
def frontKeep := Scan.scanKeep ++ ["c@1484"]
def frontInput (byte : BitVec 8) (cursor base : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("s@1319.base",u64 base)]
def frontReads (variant : Bool) (byte : BitVec 8) (cursor base : Nat) : Symbolic.Env :=
  [("begin@1610",u64 cursor)] ++
    (if variant then [] else [("$lhs26",u64 cursor),("$rhs27",u64 base)]) ++ frontInput byte cursor base

theorem front_certificate (variant : Bool) (byte : BitVec 8) (cursor base : Nat)
    (white : spaceByte byte.toNat = false) (slash : byte ≠ 47) :
    ∃ out, pureExec (locals variant) frontKeep (frontInput byte cursor base)
      (frontRest variant) = .ok (out,.normal) ∧
      ∀ nv ∈ frontReads variant byte cursor base, Symbolic.read out nv.1 = .ok nv.2 := by
  have notSpace : byte ≠ 32 := by
    intro eq; subst byte; cases white
  have notTab : byte ≠ 9 := by
    intro eq; subst byte; cases white
  have notSpaceNat : byte.toNat ≠ 32 := fun h => notSpace (BitVec.eq_of_toNat_eq h)
  have notTabNat : byte.toNat ≠ 9 := fun h => notTab (BitVec.eq_of_toNat_eq h)
  have notSlashNat : byte.toNat ≠ 47 := fun h => slash (BitVec.eq_of_toNat_eq h)
  change byte ≠ 32#8 at notSpace
  change byte ≠ 9#8 at notTab
  change byte ≠ 47#8 at slash
  cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | simp only [bits_beq,Width.bits,BitVec.toNat_ofNat,BitVec.toNat_eq,Nat.reduceMod,BEq.beq,instBEqWidth.beq,
        show (32#8).toNat = 32 from rfl,
        show (9#8).toNat = 9 from rfl,
        show (47#8).toNat = 47 from rfl,
        notSpaceNat,notTabNat,notSlashNat,decide_false,ite_false,Bool.false_eq_true]
    | solve | simp [frontInput,frontKeep,Scan.scanKeep,Scan.scanReadonly,
        Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Value.asBool,
        u64,u8,unsigned_eq,byte_eq_eval,notSpace,notTab,slash,Width.bits,bits_beq,BitVec.toNat_eq,BEq.beq,instBEqWidth.beq,show (32#8).toNat = 32 from rfl,
        show (9#8).toNat = 9 from rfl,
        show (47#8).toNat = 47 from rfl,
        notSpaceNat,notTabNat,notSlashNat,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl,
        Bind.bind,Except.bind,Pure.pure,Except.pure] <;> (first | rfl | omega)
    | solve | rfl),?_⟩
  all_goals
    intro nv member
    simp only [frontReads,Bool.false_eq_true,ite_false,ite_true,
      frontInput,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false,or_assoc] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [frontInput,Symbolic.read,List.find?,Option.toExcept,u64,u32,Width.bits]

def vendor (variant : Bool) : Stmt := code variant "RLBRLL"
def route (variant : Bool) : Stmt := code variant "RLBRLRLL"
def vendorInput (byte : BitVec 8) (cursor : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("i@1393",u64 cursor)]
def routeKeep := Scan.scanKeep ++ ["c@1484","begin@1610"]

theorem vendor_nondash (variant : Bool) (byte : BitVec 8) (cursor : Nat) (dash : byte ≠ 45) :
    ∃ out, pureExec (locals variant) routeKeep (vendorInput byte cursor)
      (vendor variant) = .ok (out,.normal) ∧
      ∀ nv ∈ [("vendor@1684",u64 cursor),("kind@1773",u32 0)],
        Symbolic.read out nv.1 = .ok nv.2 := by
  have notDashNat : byte.toNat ≠ 45 := fun h => dash (BitVec.eq_of_toNat_eq h)
  change byte ≠ 45#8 at dash
  cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | simp only [bits_beq,Width.bits,BitVec.toNat_ofNat,BitVec.toNat_eq,Nat.reduceMod,BEq.beq,instBEqWidth.beq,
        show (45#8).toNat = 45 from rfl,
        notDashNat,decide_false,ite_false,Bool.false_eq_true]
    | solve | simp [vendorInput,routeKeep,Scan.scanKeep,Scan.scanReadonly,
        Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Value.asBool,
        u64,u8,u32,unsigned_eq,byte_eq_eval,dash,Width.bits,bits_beq,BitVec.toNat_eq,BEq.beq,instBEqWidth.beq,show (45#8).toNat = 45 from rfl,notDashNat,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w32 == Width.w32) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl,
        Bind.bind,Except.bind,Pure.pure,Except.pure] <;> (first | rfl | omega)
    | solve | rfl),?_⟩
  all_goals
    intro nv member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> simp [frontInput,Symbolic.read,List.find?,Option.toExcept,u64,u32,Width.bits]

#print axioms front_certificate
#print axioms vendor_nondash
end S4Shape.V2.ScanJoint.Identifier
