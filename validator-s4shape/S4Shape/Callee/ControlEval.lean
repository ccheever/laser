import S4Shape.Callee.FrameRead

-- @ref LLP 0002.003#118-s4-the-route — replay every checked loop annotation and actual rank computation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanValues (exprBuffers DeclaredBuffer)
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

def ExprSupported (fn : Function) (expr : Expr) : Prop :=
  ∀ name ∈ exprBuffers expr, DeclaredBuffer fn name

def ClausesSupported (fn : Function) (clauses : List Clause) : Prop :=
  ∀ clause ∈ clauses, ExprSupported fn clause.proposition

def AnnotationSupported (fn : Function) (ann : LoopAnn) : Prop :=
  ClausesSupported fn ann.invariants ∧ ClausesSupported fn ann.iterationInvariants ∧
  ClausesSupported fn ann.rankChecks ∧ ClausesSupported fn (⟨ann.rank,ann.site⟩ :: ann.extraRanks)

theorem Sync.test (pair : Sync writes mutable i c d) (support : ExprSupported fn expr) :
    evalBool c.frame c.state expr = evalBool d.frame d.state expr := by
  simp only [evalBool,pair.expression expr support]

theorem Sync.clauseChecks {clauses : List Clause} (pair : Sync writes mutable i c d) (support : ClausesSupported fn clauses) :
    checkClauses c.frame c.state clauses = checkClauses d.frame d.state clauses := by
  induction clauses with
  | nil => rfl
  | cons clause clauses ih =>
    have first := pair.test (support clause (by simp))
    have rest := ih (fun x member => support x (by simp [member]))
    simp only [checkClauses,first,rest]

def rankValues (f : Frame) (s : State) (clauses : List Clause) : EvalM (List Int) :=
  clauses.mapM fun clause => do
    (← eval f s clause.proposition).asInt (← rankSign f clause.proposition)

theorem Sync.ranks (pair : Sync writes mutable i c d) (support : ClausesSupported fn clauses) :
    rankValues c.frame c.state clauses = rankValues d.frame d.state clauses := by
  induction clauses with
  | nil => rfl
  | cons clause clauses ih =>
    have first := pair.expression clause.proposition (support clause (by simp))
    have rest := ih (fun x member => support x (by simp [member]))
    simp only [rankValues,List.mapM_cons,first,pair.rankSign clause.proposition] at rest ⊢
    rw [rest]

structure LoopReady (fn : Function) (f : Frame) (s : State) (ann : LoopAnn)
    (previous : Option (List Nat)) (values : List Int) : Prop where
  supported : AnnotationSupported fn ann
  iteration : checkClauses f s ann.iterationInvariants = .ok none
  checks : checkClauses f s ann.rankChecks = .ok none
  ranks : rankValues f s (⟨ann.rank,ann.site⟩ :: ann.extraRanks) = .ok values
  nonnegative : ((⟨ann.rank,ann.site⟩ :: ann.extraRanks).zip values).find?
    (fun (_,rank) => rank < 0) = none
  decreasing : ∀ old, previous = some old → old.length = values.length ∧
    ((⟨ann.rank,ann.site⟩ :: ann.extraRanks).zip (values.zip old)).find?
      (fun (_,rank,prev) => rank.toNat ≥ prev) = none

theorem LoopReady.replay (pair : Sync writes mutable i c d)
    (ready : LoopReady fn c.frame c.state ann previous values) :
    LoopReady fn d.frame d.state ann previous values := by
  exact ⟨ready.supported,
    (pair.clauseChecks ready.supported.2.1).symm.trans ready.iteration,
    (pair.clauseChecks ready.supported.2.2.1).symm.trans ready.checks,
    (pair.ranks ready.supported.2.2.2).symm.trans ready.ranks,
    ready.nonnegative,ready.decreasing⟩

#print axioms Sync.ranks
#print axioms LoopReady.replay
end S4Shape.Callee
