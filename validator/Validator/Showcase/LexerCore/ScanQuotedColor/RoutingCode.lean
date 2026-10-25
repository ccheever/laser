import Validator.Showcase.LexerCore.ScanQuotedColor.Column

/-!
[inferred] Scalar routing certificates specialize the three disjoint selected bytes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — no identifier, vendor or decimal calls on these routes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def routeKeep : List Name := scanKeep ++ ["c@1484","begin@1610"]

def routingEnv (byte cursor : Nat) : Symbolic.Env :=
  [("c@1484",u8 byte),
   ("i@1393",u64 cursor)]

def vendorEnv (byte cursor : Nat) : Symbolic.Env :=
  [("kind@1773",u32 0),
   ("$initializer42",u32 0),
   ("vendor@1684",u64 cursor),
   ("$initializer41",u64 cursor),
   ("$ifResult35",u64 cursor),
   ("$equalityRight37",u8 45),
   ("$equalityLeft36",u8 byte),
   ("c@1484",u8 byte),
   ("i@1393",u64 cursor)]

def identOtherEnv (byte cursor : Nat) : Symbolic.Env :=
  [("$shortCircuitResult63",.bool false),
   ("$rhs65",u64 cursor),
   ("$lhs64",u64 cursor),
   ("$shortCircuitResult63",.bool false),
   ("$shortCircuitLeft62",.bool false),
   ("$shortCircuitResult59",.bool false),
   ("$equalityRight61",u8 95),
   ("$equalityLeft60",u8 byte),
   ("$shortCircuitResult59",.bool false),
   ("$shortCircuitLeft58",.bool false),
   ("$shortCircuitResult51",.bool false),
   ("$shortCircuitResult55",.bool false),
   ("$shortCircuitLeft54",.bool false),
   ("$rhs53",u8 97),
   ("$lhs52",u8 byte),
   ("$shortCircuitResult51",.bool false),
   ("$shortCircuitLeft50",.bool false),
   ("$shortCircuitResult47",.bool false),
   ("$shortCircuitLeft46",.bool false),
   ("$rhs45",u8 65),
   ("$lhs44",u8 byte),
   ("$eagerPredicateArgument43",u8 byte),
   ("kind@1773",u32 0),
   ("$initializer42",u32 0),
   ("vendor@1684",u64 cursor),
   ("$initializer41",u64 cursor),
   ("$ifResult35",u64 cursor),
   ("$equalityRight37",u8 45),
   ("$equalityLeft36",u8 byte),
   ("c@1484",u8 byte),
   ("i@1393",u64 cursor)]

def identTickEnv (byte cursor : Nat) : Symbolic.Env :=
  [("$shortCircuitResult63",.bool false),
   ("$rhs65",u64 cursor),
   ("$lhs64",u64 cursor),
   ("$shortCircuitResult63",.bool false),
   ("$shortCircuitLeft62",.bool false),
   ("$shortCircuitResult59",.bool false),
   ("$equalityRight61",u8 95),
   ("$equalityLeft60",u8 byte),
   ("$shortCircuitResult59",.bool false),
   ("$shortCircuitLeft58",.bool false),
   ("$shortCircuitResult51",.bool false),
   ("$shortCircuitResult55",.bool false),
   ("$shortCircuitLeft54",.bool false),
   ("$rhs53",u8 97),
   ("$lhs52",u8 byte),
   ("$shortCircuitResult51",.bool false),
   ("$shortCircuitLeft50",.bool false),
   ("$shortCircuitResult47",.bool false),
   ("$rhs49",u8 90),
   ("$lhs48",u8 byte),
   ("$shortCircuitResult47",.bool true),
   ("$shortCircuitLeft46",.bool true),
   ("$rhs45",u8 65),
   ("$lhs44",u8 byte),
   ("$eagerPredicateArgument43",u8 byte),
   ("kind@1773",u32 0),
   ("$initializer42",u32 0),
   ("vendor@1684",u64 cursor),
   ("$initializer41",u64 cursor),
   ("$ifResult35",u64 cursor),
   ("$equalityRight37",u8 45),
   ("$equalityLeft36",u8 byte),
   ("c@1484",u8 byte),
   ("i@1393",u64 cursor)]

def digitOtherEnv (byte cursor : Nat) : Symbolic.Env :=
  [("$shortCircuitResult78",.bool false),
   ("$shortCircuitLeft77",.bool false),
   ("$rhs76",u8 48),
   ("$lhs75",u8 byte),
   ("$eagerPredicateArgument74",u8 byte),
   ("c@1484",u8 byte)]

def digitTickEnv (byte cursor : Nat) : Symbolic.Env :=
  [("$shortCircuitResult78",.bool false),
   ("$rhs80",u8 57),
   ("$lhs79",u8 byte),
   ("$shortCircuitResult78",.bool true),
   ("$shortCircuitLeft77",.bool true),
   ("$rhs76",u8 48),
   ("$lhs75",u8 byte),
   ("$eagerPredicateArgument74",u8 byte),
   ("c@1484",u8 byte)]

def digitEnv (byte cursor : Nat) : Symbolic.Env :=
  if byte = 96 then digitTickEnv byte cursor else digitOtherEnv byte cursor

def identEnv (byte cursor : Nat) : Symbolic.Env :=
  if byte = 96 then identTickEnv byte cursor else identOtherEnv byte cursor

theorem vendor_run (selected : QuotedColor byte) :
    Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths (routingEnv byte cursor) vendorSetup =
      .ok (vendorEnv byte cursor,none) := by
  rcases selected with rfl | rfl | rfl <;> rfl

theorem identifier_prep_run (selected : QuotedColor byte) :
    Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths (vendorEnv byte cursor) (testPrep route) =
      .ok (identEnv byte cursor,none) := by
  rcases selected with rfl | rfl | rfl
  all_goals
    simp [testPrep,route,bodyRightTail,Scan.body,Scan.outer,LaserFragment.fn_934,
      Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,Symbolic.noLengths,
      routeKeep,scanKeep,scanReadonly,vendorEnv,identEnv,identOtherEnv,identTickEnv,
      u8,u64,u32,Ty.accepts,Value.asBool,evalBinary,integer,
      BEq.beq,instBEqBinOp.beq,instBEqSignedness.beq,instBEqWidth.beq,
      Width.bits,BinOp.ctorIdx,Signedness.ctorIdx,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem identifier_test (selected : QuotedColor byte) :
    Symbolic.eval (identEnv byte cursor) Symbolic.noLengths (testExpr route) = .ok (.bool false) := by
  rcases selected with rfl | rfl | rfl <;> rfl

theorem decimal_prep_run (selected : QuotedColor byte) :
    Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths [("c@1484",u8 byte)] (testPrep decimalChoice) =
      .ok (digitEnv byte cursor,none) := by
  rcases selected with rfl | rfl | rfl <;> rfl

theorem decimal_test (selected : QuotedColor byte) :
    Symbolic.eval (digitEnv byte cursor) Symbolic.noLengths (testExpr decimalChoice) = .ok (.bool false) := by
  rcases selected with rfl | rfl | rfl <;> rfl

#print axioms identifier_prep_run
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
