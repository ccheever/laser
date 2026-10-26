import S4Shape.V2.ScanValues.Scalar
import S4Shape.V2.ScanValues.Column
import S4Shape.V2.ScanValues.LockstepSpine

-- @ref LLP 0002.003#118-s4-the-route — pin and evaluate the shared literal commit prefix up to its real emit call.
namespace S4Shape.V2.ScanValues.Commit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def emission : Stmt := subtree shapeScan.body "RLBRR".toList
def emitColumn : Stmt := subtree shapeScan.body "RLBRRR".toList
def subColumn : Stmt := subtree shapeScan.body "RLBRRRL".toList
def addColumn : Stmt := subtree shapeScan.body "RLBRRRRL".toList
def emitStatement : Stmt := subtree shapeScan.body "RLBRRRRRR".toList

def columnArithmetic : Stmt := .seq subColumn (.seq addColumn .skip)

def emitArgs : List Expr := [.local "kind@1773",.local "begin@1610",.local "i@1393",Column.value]

theorem emit_shape : emitStatement = .call [] "emit"
    [.buffer "toks",.value (.local "kind@1773"),.value (.local "begin@1610"),.value (.local "i@1393"),
      .value Column.value,.inout ["s@1319.ntok","s@1319.nref","s@1319.depth","s@1319.line", "s@1319.base",
        "s@1319.seen","s@1319.first","s@1319.second"]] ⟨"lexer.lsr",185,5,[]⟩ := rfl

theorem emission_shape : emission = .seq seenSetup emitColumn := rfl
theorem emit_column_shape : emitColumn = .seq subColumn (.seq addColumn (.seq .skip emitStatement)) := rfl

theorem sub_column_shape : subColumn =
    .seq (.guard (.safe .sub .unsigned (.local "begin@1610") (.local "s@1319.base")
      0 9007199254740991) ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW") (.seq .skip .skip) := rfl

theorem add_column_shape : addColumn = .guard
    (.safe .add .unsigned Column.difference (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW" := rfl

theorem column_exec (env : Symbolic.Env) (begin base : Nat)
    (readBegin : Symbolic.read env "begin@1610" = .ok (u64 begin))
    (readBase : Symbolic.read env "s@1319.base" = .ok (u64 base))
    (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    Symbolic.exec shapeScan.locals commitKeep noLengths env columnArithmetic = .ok (env,none) := by
  have subSafe := safe_size_sub begin base ordered (by omega)
  have addSafe := safe_size_add (begin-base) 1 (by omega)
  have subBits := ofNat64_sub begin base (by omega) ordered
  have sub : Symbolic.exec shapeScan.locals commitKeep noLengths env subColumn = .ok (env,none) := by
    rw [sub_column_shape]
    apply Symbolic.pure_seq
    · apply pure_guard
      simp [Symbolic.eval,readBegin,readBase,u64,subSafe,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · rfl
  have add : Symbolic.exec shapeScan.locals commitKeep noLengths env addColumn = .ok (env,none) := by
    rw [add_column_shape]
    apply pure_guard
    simp [Symbolic.eval,Column.difference,readBegin,readBase,u64,unsigned_sub,Width.bits,subBits,
      addSafe,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact Symbolic.pure_seq sub (Symbolic.pure_seq add rfl)

theorem emission_spine : ScanSplit.Commit.Spine (.seq seenSetup columnArithmetic) emitStatement emission := by
  rw [emission_shape,emit_column_shape]
  exact .seq _ (.seq _ (.seq _ (.last _ _)))

def tasks (rest : List Task) : List Task := .stmt classification :: .stmt increment :: .stmt emission :: rest

#print axioms emit_shape
#print axioms column_exec
#print axioms emission_spine
end S4Shape.V2.ScanValues.Commit
