import S4Shape.V2.ScanJoint.StringLoopRow

-- @ref LLP 0002.003#118-s4-the-route — the string loop shares the existing cursor checks and a paired scalar test.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def prep : Stmt := match loop true with | .while p _ _ _ => p | _ => .skip
def condition : Expr := match loop true with | .while _ c _ _ => c | _ => .lit (.bool false)
def annotation : LoopAnn := match loop true with | .while _ _ a _ => a | _ => ScanProgress.expectedAnnotation
def body : Stmt := match loop true with | .while _ _ _ b => b | _ => .skip

theorem loop_shape : loop true = .while prep condition annotation body := rfl
theorem condition_shape : condition = .binary .lt .unsigned (.local "i@1393") (.local "end@1289") := rfl

theorem invariant_shape : annotation.invariants.map Clause.proposition =
    (ScanProgress.Decimal.ann .whole).invariants.map Clause.proposition := rfl
theorem rankchecks_shape : annotation.rankChecks.map Clause.proposition =
    (ScanProgress.Decimal.ann .whole).rankChecks.map Clause.proposition := rfl
theorem rank_shape : annotation.rank = (ScanProgress.Decimal.ann .whole).rank := rfl
theorem extras_shape : annotation.extraRanks = [] := rfl
theorem iteration_shape : annotation.iterationInvariants = [] := rfl

theorem target_checks (h : ScanProgress.Decimal.Facts a c pos finish)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    checkClauses c.frame c.state annotation.invariants = .ok none ∧
      checkClauses c.frame c.state annotation.rankChecks = .ok none ∧
      eval c.frame c.state annotation.rank = .ok (u64 (finish-pos)) := by
  exact ⟨ScanSplit.Quoted.clauses_transfer invariant_shape.symm
      (ScanProgress.Decimal.loop_invariants .whole h ordered bound),
    ScanSplit.Quoted.clauses_transfer rankchecks_shape.symm
      (ScanProgress.Decimal.loop_rankchecks .whole h ordered bound),
    by rw [rank_shape]; exact ScanProgress.Decimal.loop_rank .whole h ordered bound⟩

theorem frozen_prep_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ out, CoreRules.Symbolic.execControl
      (CoreRules.Symbolic.controlReadAtom LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths a)
        (CoreRules.Symbolic.byteFetch "b" a.source (a.n+64) m))
      LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths a)
      (ScanSplit.Quoted.quoteEnv pos finish) ScanSplit.Quoted.quotePrep = .ok (out,.normal) ∧
      CoreRules.Symbolic.eval out CoreRules.Symbolic.noLengths ScanSplit.Quoted.quoteCondition =
        .ok (.bool (decide (pos < finish))) ∧
      CoreRules.Symbolic.read out "i@1393" = .ok (u64 pos) ∧
      CoreRules.Symbolic.read out "closed@2835" = .ok (.bool false) := by
  exact ⟨ScanSplit.Quoted.quotePrepEnv pos finish,rfl,ScanSplit.Quoted.quote_test pos finish bound ordered hn,rfl,rfl⟩

theorem prep_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ out, Color.exec a m (ScanSplit.Quoted.quoteEnv pos finish) prep = .ok (out,.normal) ∧
      Symbolic.eval out Symbolic.noLengths condition = .ok (.bool (decide (pos < finish))) ∧
      Symbolic.read out "i@1393" = .ok (u64 pos) ∧
      Symbolic.read out "closed@2835" = .ok (.bool false) := by
  refine ⟨_,rfl,?_,rfl,rfl⟩
  simp [condition_shape,Symbolic.eval,Symbolic.read,ScanSplit.Quoted.quoteEnv,List.find?,Option.toExcept,
    u64,Width.bits,unsigned_lt,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show pos < 2^64 by omega),
    Nat.mod_eq_of_lt (show finish < 2^64 by omega),Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms target_checks
#print axioms prep_certificate
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
