import S4Shape.V2.Scan.DecimalLockstep
import Validator.Showcase.FragmentV1Rules.Conversions

/-!
[inferred] Evaluate the two concrete decimal-entry prefixes. Neither prefix
calls a helper on a digit byte; later call substitution remains separate.
-- @ref LLP 0002.003#118-s4-the-route — literal and frozen entry certificates at the same byte cursor.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (setup test)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def vendorSetup : Stmt := match rightTail with
  | .seq (.seq vendor _) _ => vendor | _ => .skip

def classification : Stmt := match rightTail with
  | .seq (.seq _ (.seq (.seq _ flags) _)) _ => flags | _ => .skip

def increment : Stmt := match rightTail with
  | .seq (.seq _ (.seq _ inc)) _ => inc | _ => .skip

def emission : Stmt := match rightTail with
  | .seq _ emit => emit | _ => .skip

def entryKeep : List Name := Scan.scanReadonly.filter (· != "bad_col@1360") ++ ["i@1393"]
def entryEnv (cursor base finish : Nat) : Hoare.Symbolic.Env :=
  [("i@1393",u64 cursor),("end@1289",u64 finish),("s@1319.base",u64 base)]

def entryLocals (variant : Bool) : List Local := if variant then shapeScan.locals else LaserFragment.fn_934.locals

def entryExec (variant : Bool) (a : EntryInput) (m : Mem) (e : Hoare.Symbolic.Env) (s : Stmt) :=
  execControl (controlReadAtom (entryLocals variant) entryKeep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) (entryLocals variant) entryKeep (Scan.sourceLengths a) e s

def vendorCode (variant : Bool) : Stmt := if variant then vendorSetup else ScanSplit.vendorSetup
def routeCode (variant : Bool) : Stmt := if variant then route else ScanSplit.route
def numericCode (variant : Bool) : Stmt := if variant then numeric else LaserFragment.stmt_934_0

def vendorInput (cursor byte : Nat) : Hoare.Symbolic.Env :=
  [("c@1484",u8 byte),("i@1393",u64 cursor)]
def dispatchInput (cursor byte : Nat) : Hoare.Symbolic.Env :=
  [("c@1484",u8 byte),("i@1393",u64 cursor),("vendor@1684",u64 cursor)]

theorem vendor_certificate (variant : Bool) (a : EntryInput) (m : Mem) (cursor byte : Nat)
    (hn : cursor < 2^64) (digit : digitByte byte = true) :
    ∃ e, entryExec variant a m (vendorInput cursor byte) (vendorCode variant) = .ok (e,.normal) ∧
      Hoare.Symbolic.read e "vendor@1684" = .ok (u64 cursor) ∧
      Hoare.Symbolic.read e "c@1484" = .ok (u8 byte) ∧
      Hoare.Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  have digits : 48 ≤ byte ∧ byte ≤ 57 := by simpa [digitByte] using digit
  have byte8 : byte < 256 := by omega
  have notDash : byte ≠ 45 := by omega
  cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,vendorInput,entryKeep,Scan.scanReadonly,Hoare.Symbolic.eval,
        Hoare.Symbolic.read,List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
        u64,u8,Ty.accepts,unsigned_eq,Width.bits,bits_beq,Value.asBool,Nat.mod_eq_of_lt] <;>
        (first | rfl | omega | constructor <;> rfl)
    | solve | rfl),?_,?_,?_⟩
  all_goals simp [vendorInput,Hoare.Symbolic.read,List.find?,Option.toExcept,u64,u8]

theorem numeric_test (variant : Bool) : test (numericCode variant) =
    if variant then .andThen
      (.binary .ge .unsigned (.local "c@1484") (.lit (u8 48)))
      (.binary .le .unsigned (.local "c@1484") (.lit (u8 57)))
    else .local "$shortCircuitResult78" := by cases variant <;> rfl

theorem numeric_certificate (variant : Bool) (a : EntryInput) (m : Mem) (cursor byte : Nat)
    (digit : digitByte byte = true) :
    ∃ e, entryExec variant a m (vendorInput cursor byte) (setup (numericCode variant)) = .ok (e,.normal) ∧
      Hoare.Symbolic.eval e (Scan.sourceLengths a) (test (numericCode variant)) = .ok (.bool true) := by
  have digits : 48 ≤ byte ∧ byte ≤ 57 := by simpa [digitByte] using digit
  have byte8 : byte < 256 := by omega
  have byte64 : byte < 2^64 := by omega
  cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,vendorInput,entryKeep,Scan.scanReadonly,Hoare.Symbolic.eval,
        Hoare.Symbolic.read,List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
        u64,u8,Ty.accepts,unsigned_eq,unsigned_lt,unsigned_gt,unsigned_ge,unsigned_le,Width.bits,bits_beq,
        Value.asBool,Nat.mod_eq_of_lt] <;> (first | rfl | omega | constructor <;> rfl)
    | solve | rfl),?_⟩
  all_goals simp (disch := omega) [*,numeric_test,Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,
    vendorInput,u64,u8,unsigned_eq,unsigned_lt,unsigned_gt,unsigned_ge,unsigned_le,Value.asBool,Width.bits,
    bits_beq,Nat.mod_eq_of_lt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms vendor_certificate
#print axioms numeric_certificate
end S4Shape.V2.ScanProgress.Decimal
